//! Real lookup selection, queue and slot cursor over inert public metadata.
#![allow(dead_code)]
extern crate self as aurora_net;
pub mod build {
    #[derive(Default)]pub struct ObjectProps{pub full:bool,pub creator_id:uuid::Uuid,pub owner_id:uuid::Uuid,pub name:String}
}
#[path="../overlay/blocked_lookup.rs"]mod lookup;
use std::{collections::HashSet,time::{Duration,Instant}};use uuid::Uuid;
#[test]fn a_family_reply_cannot_hide_a_complete_creator_reply_in_another_cache(){
    let partial=build::ObjectProps{name:"Family name".into(),..Default::default()};
    let full=build::ObjectProps{full:true,creator_id:Uuid::from_u128(8),owner_id:Uuid::from_u128(9),name:"Full name".into()};
    let chosen=lookup::preferred([&full,&partial]).unwrap();assert_eq!(chosen.creator_id,Uuid::from_u128(8));assert_eq!(chosen.name,"Full name");
    let chosen=lookup::preferred([&partial,&full]).unwrap();assert_eq!(chosen.creator_id,Uuid::from_u128(8));
    assert!(lookup::preferred(std::iter::empty()).is_none());
}
#[test]fn late_reads_retry_after_timeout_and_fresh_rows_cannot_be_starved(){
    let mut q=lookup::Requests::default();let now=Instant::now();let ids:Vec<_>=(1..=20).map(Uuid::from_u128).collect();
    let first=q.schedule(ids.clone(),now,100);assert_eq!(first.len(),8);
    let second=q.schedule(ids.clone(),now+Duration::from_secs(1),8);assert_eq!(second.len(),8);assert!(first.iter().all(|id|!second.contains(id)));
    let rest=q.schedule(ids.clone(),now+Duration::from_secs(2),8);assert_eq!(rest.len(),4);
    assert!(q.schedule(ids.clone(),now+Duration::from_secs(29),8).is_empty());
    let fresh=Uuid::from_u128(30);let mut all=ids.clone();all.push(fresh);
    let retries=q.schedule(all,now+Duration::from_secs(31),8);assert_eq!(retries[0],fresh);assert!(retries[1..].iter().all(|id|first.contains(id)));
    q.force([ids[0]]);assert_eq!(q.schedule([ids[0]],now+Duration::from_secs(32),8),vec![ids[0]]);
    q.prune(&HashSet::from([fresh]));assert_eq!(q.schedule([ids[0]],now+Duration::from_secs(33),8),vec![ids[0]],"dropped rows do not retain stale retry state");
}
#[test]fn sparse_slots_are_visited_and_wrap_without_using_the_live_object_count(){
    let mut scan=lookup::Scan::default();assert_eq!(scan.step(0),None);
    let visited:Vec<_>=(0..9).map(|_|scan.step(9).unwrap()).collect();assert_eq!(visited,(0..9).collect::<Vec<_>>());assert_eq!(scan.step(9),Some(0));assert_eq!(scan.step(2),Some(1));assert_eq!(scan.step(2),Some(0));
}
