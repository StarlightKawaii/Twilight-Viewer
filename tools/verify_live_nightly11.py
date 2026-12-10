"""Download the archives linked by the live site and compare them with the tested release."""
import hashlib
from html.parser import HTMLParser
import json
from pathlib import Path
import plistlib
import sys
import urllib.parse
import urllib.request
import zipfile

approved={"Mac":"7efdc42178117408d4507f2c131128baeff4594ed840cbe7d7d0059fb615a66b","Windows":"9817f80461fc3e18c26a73d1cc446fcd4070f2a93471411c84feeacbc69fc112"}
version='0.1.5-nightly.11'
site='https://www.starlightkawaii.com/twilight-viewer'
platform=sys.argv[1]
agent={'Mac':'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)','Windows':'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'}[platform]
def open_url(url, method='GET'):
    return urllib.request.urlopen(urllib.request.Request(url,method=method,headers={'User-Agent':agent,'Cache-Control':'no-cache'}),timeout=90)
class Page(HTMLParser):
    def __init__(self):
        super().__init__();self.sections=[];self.links={};self.images=[];self.text=[]
    def handle_starttag(self, tag, attrs):
        a=dict(attrs)
        if tag=='section':self.sections.append(a.get('id'))
        if tag=='a' and self.sections: self.links.setdefault(self.sections[-1],[]).append(a.get('href',''))
        if tag=='img' and 'tw-explore' in self.sections and '/media/nightly11-cottage-' in a.get('src',''):self.images.append(a['src'])
    def handle_endtag(self, tag):
        if tag=='section' and self.sections:self.sections.pop()
    def handle_data(self,t):self.text.append(t)
page=Page();page.feed(open_url(site).read().decode())
links=page.links['photo-mode-update']
archives=[url for url in links if url.endswith('.zip')]
assert len(archives)==2 and all(u.startswith('https://github.com/StarlightKawaii/Twilight-Viewer/releases/download/v'+version+'-build36/') for u in archives)
assert any('/v'+version+'-build36/' in u and u.endswith('-source.tar.gz') for u in links)
assert 'Build 36' in ''.join(page.text)
suffix={'Mac':'-Mac-arm64.zip','Windows':'-Windows-x64.zip'}[platform]
url=next(x for x in archives if x.endswith(suffix))
summary=open_url(url.rsplit('/',1)[0]+'/SHA256SUMS.txt').read().decode()
checksums={name:sha for sha,name in (line.split() for line in summary.splitlines())}
name=url.rsplit('/',1)[1]
digest=hashlib.sha256()
with open_url(url) as src, open(name,'wb') as dst:
    while block:=src.read(1<<20):
        digest.update(block);dst.write(block)
assert digest.hexdigest()==checksums[name]==approved[platform]
with zipfile.ZipFile(name) as z:
    if platform=='Mac':
        info=plistlib.loads(z.read('Twilight Viewer.app/Contents/Info.plist'))
        assert info['CFBundleVersion']=='36' and info['CFBundleShortVersionString']=='0.1.5'
        assert b'0.1.5-nightly.11' in z.read('Twilight Viewer.app/Contents/MacOS/twilight-viewer')
    else:
        binary=next(n for n in z.namelist() if n.lower().endswith('twilight-viewer.exe'))
        payload=z.read(binary)
        assert payload[:2]==b'MZ' and version.encode() in payload
    assert b'Nightly 11 personal weather checks passed' in (z.read('Twilight Viewer.app/Contents/MacOS/twilight-viewer') if platform=='Mac' else payload)
print('Verified',platform,'Nightly 11 Build 36',digest.hexdigest(),flush=True)
assert 'Download Nightly for '+('Apple Silicon Mac' if platform=='Mac' else 'Windows x64') in page.text
stable=[url for url in page.links['downloads'] if url.endswith('.zip')]
assert len(stable)==2 and all('/v0.1.4/' in url for url in stable)
for href in stable:
    with open_url(href,'HEAD') as r:assert r.status==200
gallery={
  "city": "e216e15a4dd7b8aadece89807c0dced8f40fc759",
  "manual": "b342d1539467168dd339b16f979316435f082e7e",
  "night": "8aefaa53728a1c6f1632100ed8ed58eba52d3a7d",
  "observer": "94df0f5cd9f4500ec364c7876bd8a7df586fc2aa",
  "rain": "281a418af41a1a827c62d97a45485ef4fe81ff1a",
  "setup": "abddc2f44bc94bc822a244932222dd32c6247e92",
  "snow": "46d8f1b8cd063b6dd9eaaa2390c8e0ef4e8b3b22"
}
prefix='/twilight-viewer/media/nightly11-cottage-'
assert set(page.images)=={prefix+scene+'.webp'+('?build=36' if scene in {'setup','city','manual'} else '') for scene in gallery} and len(page.images)==len(gallery)
for src in page.images:
    with open_url(urllib.parse.urljoin(site,src)) as r:
        data=r.read()
        assert r.headers.get_content_type()=='image/webp' and data[:4]==b'RIFF' and data[8:12]==b'WEBP'
        blob=hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
        assert blob==gallery[urllib.parse.urlsplit(src).path[len(prefix):-5]],src
changelog=open_url(site+'/changelog').read().decode()
assert all(t in changelog for t in ['Nightly 11 · Personal weather','Build 36','at or below freezing','Parcel','-build36'])
print('Live download:',url,'SHA-256:',digest.hexdigest(),flush=True)
