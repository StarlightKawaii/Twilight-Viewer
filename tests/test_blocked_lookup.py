from pathlib import Path
import os,tempfile,unittest
import test_profile_tab as harness
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]
class BlockedLookupTests(unittest.TestCase):
    def test_complete_metadata_bounded_retries_and_sparse_slot_progress(self):
        harness.ProfileTabTests().run_harness('blocked_lookup_harness.rs',['uuid'])
    def test_texture_and_mesh_names_resolve_before_gpu_faces_exist(self):
        source=(ROOT/'overlay/blocked_links.rs').read_text()
        slot_source=(ROOT/'upstream/crates/aurora-viewer/src/world/objects.rs').read_text()
        with tempfile.TemporaryDirectory(prefix='twilight-block-links-') as folder:
            snippets={'TWILIGHT_BLOCK_LINKS':'macro_rules! block_links {()=>{'+function(source,'pub(super) fn twilight_update_safety_links(').replace('pub(super)','pub(crate)',1)+'};}', 'TWILIGHT_SLOT_COUNT':'macro_rules! slot_count {()=>{'+function(slot_source,'pub(crate) fn twilight_slot_count(')+'};}'}
            old={k:os.environ.get(k)for k in snippets}
            try:
                for key,value in snippets.items():
                    path=Path(folder)/key;path.write_text(value);os.environ[key]=str(path)
                harness.ProfileTabTests().run_harness('blocked_links_harness.rs',['uuid','egui'])
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
