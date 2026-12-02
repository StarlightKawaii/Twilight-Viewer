# Twilight Viewer — Mac test checklist

For the current **Apple Silicon Mac build: 0.1.4-dev.15** (build 0.1.4.19).
Check one section at a time. Tick a box only when the expected result happens.
Leave unavailable tests unticked and write why.

**Automatic check — December 2, 2026:** The command-line version check passed.
An isolated offline launch reported macOS audio/window-service errors and timed
out before a screenshot. Visual and audio checks remain unconfirmed. The
checklist below records the manual checks still needed.

**Your test record:** Date: ___ · macOS version: ___ · Viewer version: ___

## 1. Start and graphics limits

- [ ] Open the Mac ZIP, extract it and start Twilight. The login screen draws normally, with the right Twilight name and version.
- [ ] Use Recommended graphics. The scene stays visible and the controls remain responsive.
- [ ] Open the expensive graphics choices and Photo Quality Boost. Unsupported choices stay disabled or are limited; saved presets must not bypass those limits. Do not try to force a crash.
- [ ] Restart once. Your allowed settings return. Twilight Visual Effects stays off unless you enabled it; fae mist has its own setting.

## 2. Camera, body and HUD controls

- [ ] In third person, press A and D. Your avatar turns rather than strafing.
- [ ] Enter first-person view and look around slowly, then turn faster. Note any jumping, sticking or uneven movement.
- [ ] Look down in first person. Your body is visible and your own head does not cover the camera. Check that another person still sees your head normally.
- [ ] Move the Forward/back and Up/down camera sliders, then Reset. The view changes smoothly and Reset returns it to the normal eye position.
- [ ] Hold Alt and click/right-click your HUD in first person. The HUD responds and its usual menu appears. Release Alt and check camera control again.
- [ ] Move near your own mesh items. They should not vanish too early. Very close camera clipping can still happen.

## 3. Transparency and loading

- [ ] Wear the Little Days HUD. Its texture lettering, buttons and overlapping transparent layers stay visible.
- [ ] Check glass, hair and layered clothing from several camera angles. Record missing faces, solid black areas or layers appearing in front of the wrong object.
- [ ] Enter a place normally and wait for loading. Meshes and textures finish appearing; the loading mist clears. Avatar name tags sit near their heads.

## 4. Inventory, outfits and previews

- [ ] Open Inventory, Outfits and the Appearance/Preview side tabs. Content fits without the window resizing itself or leaving the appearance preview blank.
- [ ] Check the private avatar preview. It shows a T-pose while your in-world avatar keeps its normal pose or dance.
- [ ] Right-click one of your worn attachments. Show in Inventory, Edit and Detach act on the correct item, with existing restrictions respected.
- [ ] Preview one of your permitted textures and try its zoom controls. Preview a permitted mesh in 3D. If an inventory object has no accessible preview data, it should explain the limit rather than bypass permissions.

## 5. Menus, people and maps

- [ ] Check the marble background with two window colours, then try window transparency on and off. Text and buttons stay readable. Chat has comfortable spacing and Enter returns control as intended.
- [ ] Select a person and a group. The correct profile/group page opens on the right. Your own entry appears at the top of the people list.
- [ ] Select a favourite location. Its location appears on the map. The circular minimap, rotating compass and nearby list work; the distance slider changes the list's range.
- [ ] Check the bottom toolbar icons and hover effects. The short first-person help message appears near the top centre and disappears after about five seconds.

## 6. Rezzing, permissions and reports

Use your own items in a place where you have permission to build.

- [ ] With the correct group active if required, rez an item on ground, a prim surface and a mesh surface. Valid surfaces work. A place without rez permission still refuses correctly.
- [ ] Open the World menu. Parcel and region controls respect your actual permissions.
- [ ] Check object export with an item you created and an item you own but did not create. Ownership and creator checks remain enforced; protected content must not become exportable.
- [ ] If an item is naturally flagged by the safety system, inspect its available name, owner/creator and reason. Unblocking must not bypass hard GPU limits. Opening a report lets you review it before sending. Do not submit a fake abuse report for this test.

## 7. Busy places and Auto Graphics

- [ ] In an ordinary busy place, enable Auto Graphics. Watch whether the heaviest texture/mesh load is reduced while the scene remains usable. About 30 FPS is a goal, not a guaranteed minimum.
- [ ] Enable mist avatars and Keep Friends Visible. Friends stay fully rendered. Mist avatars keep dancing when performance allows; any automatic pause affects only your local view.
- [ ] Let performance recover. Temporary reductions ease back without repeatedly flickering. Record the FPS before and after; do not deliberately overload the computer to trigger a warning.

## 8. Sound, media and closing

- [ ] With someone who agrees to help, check voice, mute and one trusted media source. They work only when enabled and permitted.
- [ ] Open Quit and choose Cancel, then Quit again. The confirmation matches Twilight's style, Cancel keeps the app open and Quit closes it cleanly.

## If something fails

Stop that test if the screen goes black, the app repeatedly loses its graphics
device, or the computer stops responding. Do not disable a safety limit to keep
testing. Note the problem when the computer is responsive again.

Copy this for each issue:

- **Test:**
- **What I did:**
- **What I expected:**
- **What happened:**
- **Viewer and macOS versions:**
- **Graphics settings / Auto Graphics on or off:**
- **FPS before and after, if visible:**
- **Screenshot or short clip:**

Check screenshots and logs for private chat, names and account details before
sharing them. Never include a password, login token or full unreviewed log.
