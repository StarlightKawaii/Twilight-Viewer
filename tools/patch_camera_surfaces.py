"""Stabilize animated first-person eyes, route lateral keys by view and texture UI faces."""


def apply(root, read, write, edit):
    b='crates/aurora-viewer/src/'
    for name in ['twilight.rs','twilight_state.rs','first_person_eye.rs']:
        write(b+'app/'+name,(root/'overlay'/name).read_text())
    write(b+'ui/twilight_surface.rs',(root/'overlay/twilight_surface.rs').read_text())
    write(b+'scene/texture_retry.rs',(root/'overlay/texture_retry.rs').read_text())
    path=b+'app.rs'
    old='(self.settings.twilight_mmo_interface || self.shift != self.settings.arrows_strafe)'
    text=read(path)
    if text.count(old)!=3: raise ValueError('Lateral movement sites changed')
    write(path,text.replace(old,'self.twilight_lateral_keys_strafe()'))
    edit(path,'                frame.eye_offset = self.scene.eyes_offset(&self.world, &self.world.agent_id);','''                let eyes = self.scene.eyes_offset(&self.world, &self.world.agent_id);
                frame.eye_offset = self.twilight_smoothed_eyes(eyes, frame.dt, camera_settings.mouselook_follow_eyes);''')
    edit(path,'''                ui::menu::glaze(ui.ctx(), &self.palette);
            }
            windows_ms''','''                ui::menu::glaze(ui.ctx(), &self.palette);
            }
            ui::twilight_surface::paint(ui.ctx(), &self.palette);
            windows_ms''')
    edit(b+'ui/mod.rs','pub(crate) mod twilight_fae;','pub(crate) mod twilight_fae;\npub(crate) mod twilight_surface;')
    path=b+'scene/textures.rs'
    edit(path,'use uuid::Uuid;','use uuid::Uuid;\n\n#[path = "texture_retry.rs"]\nmod texture_retry;')
    edit(path,'''                let backoff = 2u64.pow(e.failures.min(6));
                e.retry_at = Some(Instant::now() + Duration::from_secs(backoff));
                // the asset CDN answers 403 for a missing asset (S3), as for
                // meshes; LLTextureFetchWorker gives up on it as on any
                // failed GET (WAIT_HTTP_REQ, "Fail harder")
                e.gone = matches!(r.status, 403 | 404);
                if e.gone {
                    e.retry_at = Some(Instant::now() + Duration::from_secs(600));
                }''','''                // One ordinary retry can recover a temporary 403 or a
                // changed region's asset capability. Repeated refusals keep
                // the existing long cooldown; the server remains authoritative.
                let (gone, seconds) = texture_retry::retry_policy(r.status, e.failures);
                e.gone = gone;
                e.retry_at = Some(Instant::now() + Duration::from_secs(seconds));''')
    edit(path,'''        // the asset CDN answers 403 for a missing asset, as 404: given up
        // at once, asked again in ten minutes
        fail(&mut s, 1, 403);
        fail(&mut s, 2, 404);''','''        // A first 403 gets one short normal retry; confirmed refusals and
        // missing assets then use the same ten-minute cooldown.
        fail(&mut s, 1, 403);
        assert!(!s.entries[&id(1)].gone && !s.is_unavailable(&id(1)));
        assert!(s.entries[&id(1)].retry_at.is_some_and(|t| t < Instant::now() + Duration::from_secs(3)));
        fail(&mut s, 1, 403);
        fail(&mut s, 2, 404);''')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

## Twilight view controls and panel fabric

`app/first_person_eye.rs` smooths animated local eye translation without
filtering mouse aim, world movement or seat rotation. Session state resets
the filter across views. The same lateral-key rule drives keyboard controls,
the Controls window and double-tap running. `ui/twilight_surface.rs` reuses
the button artwork's cloth on existing rounded panel faces after layout and
fading, preserving alpha and interaction geometry. `scene/texture_retry.rs`
allows one short normal retry after an initial 403, then the existing cooldown.
''')
    write('TASKS.md',read('TASKS.md')+'''

## Twilight camera and surface follow-up

- Smooth animated first-person eye translation; A/D turns in third person
  including Shift running, and strafes in first person. Existing explicit
  strafe keys, mouse steering and VR handling retain their native paths.
- Reuse existing cloth artwork on menu and panel backgrounds with cached
  texture sampling and the same opacity/fades.
- Retry an initially refused texture once before the normal long cooldown.
  Live-world camera feel and server texture recovery need human confirmation.
''')
