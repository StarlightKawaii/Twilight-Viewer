"""Compile the pinned GeoNames catalogue into the viewer's offline city index."""
import zipfile
import hashlib
import io
import json
from pathlib import Path
import unicodedata
import urllib.request

SOURCE = 'https://raw.githubusercontent.com/lutangar/cities.json/16010a13ce8d15721c67ecefcda50ca7589eebec/'
WHEEL = 'https://files.pythonhosted.org/packages/48/c2/52f1b29de8839b4b55cd2641dfd722a6a94953d74fa82514e26084a92318/geonamescache-3.0.2-py3-none-any.whl'

def download(url, digest):
    with urllib.request.urlopen(url, timeout=90) as response:
        data = response.read()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError('City catalogue checksum mismatch: ' + url)
    return data

def build(source):
    archive = zipfile.ZipFile(io.BytesIO(download(WHEEL,'b830e8942f2d58c7e68782dcf4dff2ffe8c4104a35ee881ed1ad4023cefcdba4')))
    cities = json.loads(archive.read('geonamescache/data/cities1000.json')).values()
    areas = {r['code']:r['name'] for r in json.loads(download(SOURCE+'admin1.json','5f4623943a4ef606aca8635cad56aa04911c449a5c128b6168e36a4d0d646e86'))}
    countries = {code:row['name'] for code,row in json.loads(archive.read('geonamescache/data/countries.json')).items()}
    rows = set()
    for city in cities:
        code, region, name = city['countrycode'], city['admin1code'], city['name']
        area = areas.get(code+'.'+region,'')
        label = ', '.join(filter(None,(name,area,countries.get(code,code))))
        key = name.lower()
        simple = ''.join(c for c in unicodedata.normalize('NFKD',key) if not unicodedata.combining(c))
        for variant in {key,simple}:
            fields=(variant,label,code,region,str(city['latitude']),str(city['longitude']),city['timezone'])
            rows.add('\t'.join(v.replace('\t',' ').replace('\n',' ') for v in fields))
    name = 'crates/aurora-viewer/src/weather/cities.tsv'
    path = source / name
    path.write_text('\n'.join(sorted(rows))+'\n',encoding='utf-8')
    return name
