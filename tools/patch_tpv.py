"""Distinct release build IDs and creator-only SL object export."""


def apply(root, read, write, edit):
    b = 'crates/aurora-version/'
    write(b+'twilight-build.txt',(root/'overlay/twilight-build.txt').read_text())
    path=b+'build_support.rs'
    write(path,read(path)+'''\n/// The release recipe assigns a fresh numeric build to each distributed snapshot.
pub fn with_build_number(mut version: BuildVersion, number: &str) -> Result<BuildVersion, String> {
    let number = number.trim();
    let build = number.parse::<u16>().map_err(|_| "invalid Twilight build number".to_owned())?;
    if build == 0 || build.to_string() != number {
        return Err("Twilight build numbers must be positive canonical integers".to_owned());
    }
    let (base, _) = version.login.rsplit_once('.').ok_or("invalid login version")?;
    version.login = format!("{base}.{build}");
    Ok(version)
}
''')
    path=b+'build.rs'
    edit(path,'    println!("cargo:rerun-if-changed=build_support.rs");','    println!("cargo:rerun-if-changed=build_support.rs");\n    println!("cargo:rerun-if-changed=twilight-build.txt");')
    edit(path,'    let version = build_support::resolve(','    let mut version = build_support::resolve(')
    edit(path,'    println!(\n        "cargo:rustc-env=AURORA_UPDATE_TEST_BUILD={}",','''    if tag.is_some() && fixture.is_none() {
        version = build_support::with_build_number(version, include_str!("twilight-build.txt"))
            .unwrap_or_else(|error| panic!("Cannot identify Twilight release: {error}"));
    }
    println!(
        "cargo:rustc-env=AURORA_UPDATE_TEST_BUILD={}",''')
    path=b+'tests/version.rs'
    write(path,read(path)+'''\n#[test]
fn twilight_release_snapshots_have_distinct_four_part_login_versions() {
    let previous = build_support::with_build_number(resolve(Some("v0.1.4-dev.2"),None,0,None).unwrap(),"6").unwrap();
    let current = build_support::with_build_number(resolve(Some("v0.1.4-dev.3"),None,0,None).unwrap(),"7").unwrap();
    assert_eq!(previous.login,"0.1.4.6");
    assert_eq!(current.login,"0.1.4.7");
    assert_ne!(previous.login,current.login);
    for invalid in ["0","-1","07","65536","x"] {
        assert!(build_support::with_build_number(resolve(Some("v0.1.4-dev.3"),None,0,None).unwrap(),invalid).is_err());
    }
}
''')
    path='crates/aurora-viewer/src/build/export/rights.rs'
    edit(path,'''        ExportGrid::SecondLife => {
            (ours && p.creator == agent)
                || (p.scale.max_element() > cx.max_prim_scale && (p.creator == MEGAPRIM_CREATOR || p.creator == agent))
        }''','''        // TPV 2(b): every exported prim must have this resident as creator.
        // Size and full permissions do not make an exception.
        ExportGrid::SecondLife => ours && p.creator == agent,''')
    edit(path,'        assert!(prim(&c, &mega(MEGAPRIM_CREATOR, OTHER)), "the megaprims\' maker");','        assert!(!prim(&c, &mega(MEGAPRIM_CREATOR, OTHER)), "another creator, even for historical megaprims");')
    edit(path,'        assert!(prim(&c, &mega(ME, OTHER)), "ours");','        assert!(!prim(&c, &mega(ME, OTHER)), "created by us but now owned by someone else");\n        assert!(prim(&c, &mega(ME, ME)), "our own work");')
    edit(path,'fn a_megaprim_exports_when_its_maker_or_we_created_it()','fn megaprims_require_the_same_creator_and_owner_checks_as_other_prims()')
    edit(path,'''//! - Second Life: a prim we own and created; a megaprim (larger than the
//!   region allows) also when Zwagoth Klaar, who made the megaprims, created
//!   it.''','''//! - Second Life: every prim must be owned and created by this resident,
//!   including historical megaprims.''')
    edit(path,'pub const MEGAPRIM_CREATOR: Uuid =','#[cfg(test)]\nconst MEGAPRIM_CREATOR: Uuid =')
    path='crates/aurora-net/src/login.rs'
    edit(path,'    uri.contains("lindenlab.com")','    is_linden_login(uri)')
    edit(path,'''    let encrypted = to_url.scheme() == "https";
''','''    let encrypted = to_url.scheme() == "https";
    // SL credentials never leave Linden Lab, even after a prior confirmation.
    if is_linden_login(from) && (!is_linden_login(to) || !encrypted) {
        return NextServer::Refuse;
    }
''')
    edit(path,'''        assert!(matches!(
            next_server(SL_MAIN_GRID, "https://lindenlab.com.other.example/", none),
            NextServer::Ask(_)
        ));''','''        assert_eq!(
            next_server(SL_MAIN_GRID, "https://lindenlab.com.other.example/", none),
            NextServer::Refuse
        );''')
    edit(path,'''    let mut uri = req.login_uri.clone();''','''    if is_linden_login(&req.login_uri)
        && reqwest::Url::parse(&req.login_uri).is_ok_and(|url| url.scheme() != "https") {
        return Err(LoginError::Stopped(aurora_i18n::tr!("login-next-server-refused")));
    }
    let mut uri = req.login_uri.clone();''')
    write(path,read(path)+'''\n#[cfg(test)]
mod twilight_login_policy_tests {
    use super::*;
    #[test]
    fn linden_credentials_cannot_be_redirected_outside_linden_lab() {
        let accepted=vec!["other.example".to_owned(),"lindenlab.com.other.example".to_owned()];
        for to in ["https://other.example/","https://lindenlab.com.other.example/","https://lindenlab.com@other.example/","http://login.agni.lindenlab.com/"] {
            assert_eq!(next_server(SL_MAIN_GRID,to,&accepted),NextServer::Refuse,"{to}");
        }
        assert_eq!(next_server(SL_MAIN_GRID,SL_BETA_GRID,&accepted),NextServer::Follow);
        assert!(!is_linden_grid("https://other.example/?name=lindenlab.com"));
        assert!(!is_linden_grid("https://lindenlab.com.other.example/"));
        assert!(is_linden_grid(SL_MAIN_GRID));
    }
}
''')
    path='crates/aurora-viewer/src/app.rs'
    edit(path,'''        !matches!(self.settings.grid, crate::settings::GridChoice::Custom) && !(self.demo && crate::demo::home::opensim())''','''        (!matches!(self.settings.grid, crate::settings::GridChoice::Custom)
            || aurora_net::login::is_linden_login(&self.settings.login_uri()))
            && !(self.demo && crate::demo::home::opensim())''')
