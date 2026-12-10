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
        if tag=='img' and 'woodland-weather' in self.sections:self.images.append(a['src'])
    def handle_endtag(self, tag):
        if tag=='section' and self.sections:self.sections.pop()
    def handle_data(self,t):self.text.append(t)
page=Page();page.feed(open_url(site).read().decode())
links=page.links['photo-mode-update']
archives=[url for url in links if url.endswith('.zip')]
assert len(archives)==2 and all(version in u for u in archives)
suffix={'Mac':'-Mac-arm64.zip','Windows':'-Windows-x64.zip'}[platform]
url=next(x for x in archives if x.endswith(suffix))
summary=open_url(url.rsplit('/',1)[0]+'/SHA256SUMS.txt').read().decode()
checksums={name:sha for sha,name in (line.split() for line in summary.splitlines())}
name=url.rsplit('/',1)[1]
digest=hashlib.sha256()
with open_url(url) as src, open(name,'wb') as dst:
    while block:=src.read(1<<20):
        digest.update(block);dst.write(block)
assert digest.hexdigest()==checksums[name]
with zipfile.ZipFile(name) as z:
    if platform=='Mac':
        info=plistlib.loads(z.read('Twilight Viewer.app/Contents/Info.plist'))
        assert info['CFBundleVersion']=='35' and info['CFBundleShortVersionString']=='0.1.5'
        assert b'0.1.5-nightly.11' in z.read('Twilight Viewer.app/Contents/MacOS/twilight-viewer')
    else:
        binary=next(n for n in z.namelist() if n.lower().endswith('twilight-viewer.exe'))
        payload=z.read(binary)
        assert payload[:2]==b'MZ' and version.encode() in payload
assert 'Download Nightly for '+('Apple Silicon Mac' if platform=='Mac' else 'Windows x64') in page.text
stable=[url for url in page.links['downloads'] if url.endswith('.zip')]
assert len(stable)==2 and all('/v0.1.4/' in url for url in stable)
for href in stable:
    with open_url(href,'HEAD') as r:assert r.status==200
assert len(set(page.images))==5
for src in page.images:
    with open_url(urllib.parse.urljoin(site,src)) as r:
        data=r.read()
        assert r.headers.get_content_type()=='image/png' and data.startswith(b'\x89PNG\r\n\x1a\n')
        assert hashlib.sha256(data).hexdigest()==checksums[src.rsplit('/',1)[1]]
assert 'Nightly 11 · Personal weather' in open_url(site+'/changelog').read().decode()
print('Live download:',url,'SHA-256:',digest.hexdigest(),flush=True)
