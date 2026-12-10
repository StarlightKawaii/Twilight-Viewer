# Twilight Viewer privacy notice

Twilight is an independent viewer based on Aurora Viewer. This
notice covers the current Mac and Windows packages.

## Login and account information

The viewer sends normal login, simulator, asset and required viewer-statistics
traffic to the selected Second Life service. Linden Lab login requests use
HTTPS and block redirects to outside hosts.

Optional remembered login data uses separate Twilight entries in **macOS
Keychain** or **Windows Credential Manager**. When the operating-system store
is unavailable, the credential code has no fallback plaintext password file.
Settings, cache and logs use Twilight's own local folders.

## Information shared with Linden Lab

**At sign-in**, Twilight sends device identifiers with the login request. When available, one is a hash made from the Mac’s hardware serial number or the Windows system drive’s volume serial number. A hash is a code made from a value. The same computer can produce the same code on later visits.

**While you are in Second Life**, Twilight sends required viewer statistics to Linden Lab through the region you are visiting. The viewer sends a report after you arrive, about every five minutes while connected, and on a normal logout when the region accepts reports. Linden Lab uses viewer statistics to understand how people use Second Life and how well it runs.

The reports include:

- **Your computer and graphics.** Operating system, processor, memory, graphics card and driver, graphics memory and supported graphics features.
- **Your session and performance.** Session ID, viewer version and language, time connected, frame rate, network response time and traffic totals. The report also includes activity counts such as regions visited, distance traveled and avatars in view.
- **Device identifiers.** When available, the report includes your network adapter’s MAC address and the hashed device identifier described above. The MAC address is the address of a network connection on your computer. Linden Lab receives the actual adapter address when it is available.

If you connect to a different grid, Twilight derives separate device identifiers for that grid’s login host. Twilight’s pre-login graphics recommendation uses local hardware readings. The viewer-statistics reports described above begin after you enter a region.

## Optional services

Voice, parcel media, web pages, search, maps and links can contact the services
you enable or choose to visit. Those services can receive network information
such as your IP address. Their own privacy policies also apply. The existing
permission prompts and controls remain relevant.

Twilight's added camera and rendering controls run locally. The Twilight
changes add no analytics server, remote AI service or automatic crash-upload
service. Required Second Life viewer statistics remain enabled. Automatic
upstream Aurora release checks are disabled in this fork.

## Personal weather

City autocomplete searches a GeoNames index on your device. Picking a city sends its coordinates to the weather service. Applying a postal code first sends the country and code to Zippopotam.us. US locations use api.weather.gov. International locations use api.met.no. These providers see ordinary connection information, including your IP address. The viewer saves the selected location in your local settings. Weather lookups send no avatar name, region or in-world position. Choosing Manual or Legacy Environment stops refreshing the selected location.

## Logs and reports

Local chat history and logs can contain private conversations, account names
and technical details. Review and redact them before sharing. Screenshots,
bug reports and asset reports are shared when you choose to submit them.
Opening an asset report lets you review its contents before sending.

## Support and scope

Bug reports can be raised through [the Twilight Viewer issue tracker](https://github.com/StarlightKawaii/Twilight-Viewer/issues). No dedicated
public support service or response-time guarantee is offered for this viewer.

This notice is reviewed as the viewer changes. It does not replace the privacy
policies of Linden Lab or optional external services.
