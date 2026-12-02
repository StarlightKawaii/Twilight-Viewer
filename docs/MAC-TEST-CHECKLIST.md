# Twilight Viewer — manual Second Life rules checklist

These checks need a real Second Life session or a helper using the official
Second Life viewer. They are the remaining hands-on checks for the reviewed
Twilight changes. Use either the Mac or Windows build you are testing.

Tick a box only after the expected result happens. Write **Not tested** when a
setup is unavailable. Passing this list provides test evidence; the overall
compliance review remains open.

**Test record:** Date: ___ · Twilight version: ___ · Mac / Windows: ___

## Before starting

Use a place where you have permission to test. Ask a willing helper for simple
test items and observations. Use disposable items rather than anything valuable.

## 1. Content and land permissions

- [ ] **Copy, edit and give restrictions.** Have your helper give you separate test items with copy, modify or transfer restricted. Try those ordinary actions in Twilight. **Pass:** each restricted action remains blocked, matching the official viewer.
- [ ] **Object export.** Try Twilight's extra object/linkset export with an object you own but your helper created, then a linkset containing both creators' parts. Also try a control object made entirely by you. **Pass:** the other-creator and mixed-creator objects are refused, even when full-permission; your own eligible control can export. This test concerns object export, not snapshots.
- [ ] **Creator and owner information.** Note a test object's name, description, creator and owner in the official viewer. Change only Twilight's local preview/graphics controls, then compare again. **Pass:** those server-side details remain unchanged.
- [ ] **Group-only building.** On your helper's parcel configured for group building, try rezzing with the allowed group active, then without it. Include ground and mesh surfaces. **Pass:** the parcel's actual permissions decide the result; a different surface does not bypass a refusal.

## 2. Other residents' privacy

- [ ] **Hidden map location.** Have your friend move to another region and remove your permission to see them on the map. Try Locate in Twilight. **Pass:** their hidden live location is unavailable, as in the official viewer.
- [ ] **Parcel avatar/chat privacy.** If your helper has a parcel with avatar/chat privacy enabled, compare what you receive from outside it in Twilight and the official viewer. **Pass:** Twilight does not reveal avatars or chat that the official viewer's privacy rules hide. Leave this untested if you cannot arrange that parcel setup.
- [ ] **Mute and media choices.** With your helper's agreement, mute their voice in Twilight and test a short spoken phrase. Separately, keep parcel media off or decline its prompt. **Pass:** the muted voice stays inaudible and declined media does not start playing.

## 3. Shared-world behavior

- [ ] **Private avatar preview and head hiding.** While your avatar is doing a normal animation, open the T-pose preview and try first-person head hiding. Ask your helper to watch through the official viewer. **Pass:** your in-world animation continues and your head remains visible to them.
- [ ] **Local mist and animation relief.** Try mist avatars or Auto Graphics during an ordinary visit with your helper. If a local animation pause happens naturally, compare your views. **Pass:** your helper's avatar continues moving normally in their viewer; local quality changes do not change their appearance settings or shared objects. Do not deliberately overload the computer.

## 4. Live prompts and asset reports

- [ ] **Updated terms, when presented.** If Second Life naturally presents a terms prompt, check that declining keeps you logged out. **Pass:** Twilight does not continue past a refusal. Accept only if you actually agree. If no prompt appears, record Not tested.
- [ ] **Permissions in a live asset report.** If an item is naturally flagged, inspect its details and open the report for review. Use a known restricted test asset when available. **Pass:** restricted asset identifiers stay hidden, available owner/creator facts remain accurate, and you can review or cancel before sending. Do not load harmful content or send a fake abuse report for this test.

## Record a failure

- **Test name:**
- **Twilight version:**
- **What I did:**
- **What Twilight showed or allowed:**
- **What the official viewer showed or allowed:**
- **What my helper observed:**
- **Pass / Fail / Not tested:**
- **Screenshot or short note, with private information removed:**

Stop the relevant test if Twilight exposes protected information or permits a
restricted action. Do not share any unexpected exported content or private data.

## References

- [Second Life Third-Party Viewer Policy](https://secondlife.com/corporate/third-party-viewers), especially sections 1, 2 and 4.
- [Second Life terms](https://lindenlab.com/legal/second-life-terms-and-conditions).
- [Community Standards](https://lindenlab.com/legal/community-standards).

Checklist updated December 2, 2026. No item above is marked as passed yet.
