"""Offline guards against packaging the wrong platform or a damaged executable."""
import importlib.util
from pathlib import Path
import struct
import unittest

ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('windows_pe',ROOT/'tools/windows_pe.py')
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)

def executable(machine=0x8664,subsystem=2):
    data=bytearray(1024);data[:2]=b'MZ';struct.pack_into('<I',data,60,128)
    data[128:132]=b'PE\0\0'
    struct.pack_into('<HHIIIHH',data,132,machine,1,0,0,0,240,0)
    optional=152;struct.pack_into('<H',data,optional,0x20b)
    struct.pack_into('<I',data,optional+60,512)
    struct.pack_into('<H',data,optional+68,subsystem)
    struct.pack_into('<I',data,optional+108,16)
    # One initialized section, followed by a virtual zero-filled tail.
    struct.pack_into('<IIII',data,optional+240+8,1024,4096,512,512)
    return data

def version_block(key,value=b'',kind=0,children=()):
    data=bytearray(b'\0'*6+(key+'\0').encode('utf-16le'))
    while len(data)%4:data+=b'\0'
    data+=value
    for child in children:
        while len(data)%4:data+=b'\0'
        data+=child
    struct.pack_into('<HHH',data,0,len(data),len(value)//(2 if kind else 1),kind)
    return bytes(data)

class WindowsPackageTests(unittest.TestCase):
    def test_renamed_mac_binary_is_rejected(self):
        with self.assertRaisesRegex(ValueError,'Not a Windows'):
            module.PE(b'\xcf\xfa\xed\xfe'+b'\0'*1024)

    def test_console_probe_cannot_be_packaged_as_viewer(self):
        with self.assertRaisesRegex(ValueError,'GUI subsystem'):
            module.PE(executable(subsystem=3)).identity('0.1.4-dev.16',20)

    def test_wrong_architecture_is_rejected(self):
        with self.assertRaisesRegex(ValueError,'Windows x64'):
            module.PE(executable(machine=0xaa64)).identity('0.1.4-dev.16',20)

    def test_missing_resource_is_not_a_successful_viewer(self):
        with self.assertRaisesRegex(ValueError,'version resource'):
            module.PE(executable()).identity('0.1.4-dev.16',20)

    def test_imports_cannot_point_outside_initialized_file(self):
        data=executable();struct.pack_into('<II',data,152+112+8,4096+700,40)
        with self.assertRaisesRegex(ValueError,'uninitialized'):
            module.PE(data).imports()
        struct.pack_into('<II',data,152+112+8,0x90000,40)
        with self.assertRaisesRegex(ValueError,'Unmapped'):
            module.PE(data).imports()

    def test_truncated_section_is_rejected(self):
        with self.assertRaisesRegex(ValueError,'Truncated'):
            module.PE(executable()[:-1])

    def test_version_fields_are_read_by_key(self):
        child=version_block('ProductName','Twilight Viewer\0'.encode('utf-16le'),1)
        root=version_block('VS_VERSION_INFO',b'\0'*52,children=[version_block('StringFileInfo',children=[version_block('040904b0',children=[child])])])
        fixed,strings=module.version_info(root)
        self.assertEqual(len(fixed),52);self.assertEqual(strings,{'ProductName':'Twilight Viewer'})
        damaged=bytearray(root);struct.pack_into('<H',damaged,2,10000)
        with self.assertRaisesRegex(ValueError,'version value'):module.version_info(damaged)

if __name__=='__main__':unittest.main()
