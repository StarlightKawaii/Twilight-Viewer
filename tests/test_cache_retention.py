"""Expire only controlled old texture groups in temporary fixture folders."""
from pathlib import Path
import subprocess,tempfile,unittest
ROOT=Path(__file__).resolve().parents[1]
class CacheRetentionTests(unittest.TestCase):
    def test_old_groups_recent_reads_links_and_unrelated_files(self):
        with tempfile.TemporaryDirectory(prefix='twilight-cache-retention-') as folder:
            binary=Path(folder)/'checks'
            built=subprocess.run([str(ROOT/'.tools/rust/bin/rustc'),'--edition=2024','--test',str(ROOT/'tests/cache_retention_harness.rs'),'-o',str(binary)],capture_output=True,text=True)
            self.assertEqual(built.returncode,0,built.stderr)
            ran=subprocess.run([str(binary)],capture_output=True,text=True)
            self.assertEqual(ran.returncode,0,ran.stdout+ran.stderr)
