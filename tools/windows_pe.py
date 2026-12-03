"""Read Windows PE headers, imports and resources without running the program."""
from __future__ import annotations
from pathlib import Path
import struct
import mmap
from contextlib import contextmanager

@contextmanager
def open_pe(path):
    """Inspect headers/resources without loading a debug-heavy exe into RAM."""
    with Path(path).open('rb')as stream:
        with mmap.mmap(stream.fileno(),0,access=mmap.ACCESS_READ)as data:
            yield PE(data)

def version_info(data: bytes) -> tuple[bytes,dict[str,str]]:
    """Read the actual VS_VERSION_INFO fields, including aligned child blocks."""
    strings={};fixed=b''
    def block(start,limit,depth):
        nonlocal fixed
        if depth>5 or start+6>limit:raise ValueError('Invalid version block')
        length,value_length,kind=struct.unpack_from('<HHH',data,start)
        end=start+length
        if length<8 or end>limit:raise ValueError('Invalid version length')
        cursor=start+6;key_end=cursor
        while key_end+2<=end and data[key_end:key_end+2]!=b'\0\0':key_end+=2
        if key_end+2>end:raise ValueError('Unterminated version key')
        key=data[cursor:key_end].decode('utf-16le')
        cursor=(key_end+2+3)&~3
        size=value_length*(2 if kind==1 else 1)
        if cursor+size>end:raise ValueError('Invalid version value')
        value=data[cursor:cursor+size]
        if depth==0:
            if key!='VS_VERSION_INFO' or kind!=0:raise ValueError('Invalid root version block')
            fixed=value
        elif kind==1 and value_length:
            if key in strings:raise ValueError('Duplicate version field')
            strings[key]=value.decode('utf-16le').rstrip('\0')
        cursor=(cursor+size+3)&~3
        while cursor<end:
            if not any(data[cursor:end]):break
            child_length=block(cursor,end,depth+1)
            cursor=(cursor+child_length+3)&~3
        return length
    block(0,len(data),0)
    return fixed,strings

class PE:
    def __init__(self, data: bytes):
        self.data=data
        if len(data)<64 or data[:2]!=b'MZ':raise ValueError('Not a Windows executable')
        self.pe=self.unpack('<I',60)[0]
        if self.slice(self.pe,4)!=b'PE\0\0':raise ValueError('Invalid PE signature')
        self.machine,self.section_count,_,_,_,size,_=self.unpack('<HHIIIHH',self.pe+4)
        self.optional=self.pe+24
        if self.unpack('<H',self.optional)[0]!=0x20b:raise ValueError('Expected PE32+ executable')
        if not 112<=size<=4096 or not 1<=self.section_count<=96:raise ValueError('Invalid PE layout')
        self.slice(self.optional,size)
        self.subsystem=self.unpack('<H',self.optional+68)[0]
        self.headers_size=self.unpack('<I',self.optional+60)[0]
        self.directories=min(self.unpack('<I',self.optional+108)[0],(size-112)//8)
        self.sections=[]
        for i in range(self.section_count):
            p=self.optional+size+40*i
            virtual_size,virtual_address,raw_size,raw_address=self.unpack('<IIII',p+8)
            self.bounds(raw_address,raw_size)
            self.sections.append((virtual_address,virtual_size,raw_address,raw_size))

    def bounds(self, offset: int, size: int):
        if offset<0 or size<0 or offset+size>len(self.data):raise ValueError('Truncated PE data')

    def slice(self, offset: int, size: int) -> bytes:
        self.bounds(offset,size)
        return self.data[offset:offset+size]

    def unpack(self, fmt: str, offset: int):
        return struct.unpack(fmt,self.slice(offset,struct.calcsize(fmt)))

    def directory(self,index: int):
        return self.unpack('<II',self.optional+112+index*8) if index<self.directories else(0,0)

    def offset(self,rva: int) -> int:
        if 0<=rva<self.headers_size and rva<len(self.data):return rva
        for va,virtual,raw,size in self.sections:
            if va<=rva<va+max(virtual,size):
                delta=rva-va
                if delta>=size:raise ValueError('RVA points to uninitialized data')
                return raw+delta
        raise ValueError('Unmapped PE address')

    def c_string(self,rva: int) -> str:
        start=self.offset(rva);end=self.data.find(b'\0',start,min(start+1024,len(self.data)))
        if end<0:raise ValueError('Invalid PE string')
        return self.data[start:end].decode('ascii')

    def imports(self) -> list[str]:
        rva,size=self.directory(1)
        if not rva:return[]
        start=self.offset(rva);names=[]
        for i in range(min(size//20,4096)):
            entry=self.unpack('<IIIII',start+i*20)
            if not any(entry):return sorted(set(names),key=str.lower)
            name=self.c_string(entry[3])
            if Path(name).name!=name or any(c in name for c in '/\\:'):raise ValueError('Invalid DLL name')
            names.append(name)
        raise ValueError('Unterminated PE imports')

    def resources(self, wanted: int) -> list[bytes]:
        rva,size=self.directory(2)
        if not rva:return[]
        base=self.offset(rva);self.slice(base,size);found=[]
        def walk(offset,depth,matched,seen):
            if depth>3 or offset in seen:raise ValueError('Cyclic PE resource tree')
            if offset<0 or offset+16>size:raise ValueError('Invalid resource directory')
            named,ids=self.unpack('<HH',base+offset+12);count=named+ids
            if count>4096 or offset+16+count*8>size:raise ValueError('Invalid resource entries')
            for i in range(count):
                name,child=self.unpack('<II',base+offset+16+i*8)
                selected=matched if depth else name==wanted
                if not selected:continue
                if child&0x80000000:walk(child&0x7fffffff,depth+1,selected,seen|{offset})
                else:
                    if child+16>size:raise ValueError('Invalid resource payload')
                    address,length,_,_=self.unpack('<IIII',base+child)
                    found.append(self.slice(self.offset(address),length))
        walk(0,0,False,set())
        return found

    def identity(self,version: str,build: int) -> dict:
        if self.machine!=0x8664:raise ValueError('Expected a Windows x64 executable')
        if self.subsystem!=2:raise ValueError('Expected the GUI subsystem, without a console window')
        versions=self.resources(16)
        if len(versions)!=1:raise ValueError('Expected one version resource')
        fixed,strings=version_info(versions[0])
        for key,expected in {'ProductName':'Twilight Viewer','FileDescription':'Twilight Viewer','OriginalFilename':'twilight-viewer.exe','ProductVersion':version,'FileVersion':version}.items():
            if strings.get(key)!=expected:raise ValueError('Incorrect Windows identity: '+key)
        if len(fixed)!=52 or struct.unpack_from('<I',fixed)[0]!=0xfeef04bd:raise ValueError('Missing fixed version information')
        values=struct.unpack_from('<IIIIII',fixed)
        numbers=[int(x)for x in version.split('-')[0].split('.')]+[build]
        ms=(numbers[0]<<16)|numbers[1];ls=(numbers[2]<<16)|numbers[3]
        if values[2:6]!=(ms,ls,ms,ls):raise ValueError('Windows version number differs from source')
        if not self.resources(14) or not self.resources(3):raise ValueError('Windows app icon missing')
        return {'machine':'x86_64','subsystem':'windows-gui','version':version,'numeric_version':'.'.join(map(str,numbers)),'version_resource_verified':True,'icon_resource_verified':True,'authenticode_present':self.directory(4)!=(0,0),'imports':self.imports()}
