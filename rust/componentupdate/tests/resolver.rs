//! Tests for the ComponentUpdateTask decision-core port.

use ely_componentupdate::*;
use ely_metaformat::Require;

fn comp(uid: &str, version: &str) -> Component {
    Component { uid: uid.into(), version: version.into(), name: uid.into(), ..Default::default() }
}

#[test]
fn load_result_takes_the_max() {
    assert_eq!(
        compose_load_result(LoadResult::LoadedLocal, LoadResult::RequiresRemote),
        LoadResult::RequiresRemote
    );
    assert_eq!(compose_load_result(LoadResult::RequiresRemote, LoadResult::Failed), LoadResult::Failed);
    assert_eq!(
        compose_load_result(LoadResult::LoadedLocal, LoadResult::LoadedLocal),
        LoadResult::LoadedLocal
    );
}

#[test]
fn load_component_decisions() {
    let mut c = comp("x.y", "1.0");
    c.has_local_file = true;
    assert_eq!(load_component(&mut c, false, false), LoadResult::LoadedLocal);
    assert!(c.loaded);

    let mut c2 = comp("x.y", "1.0");
    assert_eq!(load_component(&mut c2, true, false), LoadResult::LoadedLocal);

    let mut c3 = comp("x.y", "1.0");
    assert_eq!(load_component(&mut c3, false, true), LoadResult::RequiresRemote);
    assert!(!c3.loaded);

    let mut c4 = comp("x.y", "1.0");
    assert_eq!(load_component(&mut c4, false, false), LoadResult::Failed);
}

#[test]
fn requirement_composition() {
    let a = RequireEx { uid: "u".into(), suggests: "1.2".into(), index_of_first_dependee: 3, ..Default::default() };
    let b =
        RequireEx { uid: "u".into(), equals_version: "1.4".into(), suggests: "1.10".into(), index_of_first_dependee: 1 };

    let merged = compose_requirement(&a, &b).unwrap();
    assert_eq!(merged.equals_version, "1.4"); // a empty -> takes b
    assert_eq!(merged.suggests, "1.10"); // newer wins by Version ordering
    assert_eq!(merged.index_of_first_dependee, 1); // min

    // conflicting equals -> error
    let c = RequireEx { uid: "u".into(), equals_version: "2.0".into(), ..Default::default() };
    let d = RequireEx { uid: "u".into(), equals_version: "3.0".into(), ..Default::default() };
    assert!(compose_requirement(&c, &d).is_err());

    // suggests "1.10" vs "1.2": 1.10 > 1.2 even though "2" > "1" lexically
    let e = RequireEx { uid: "u".into(), suggests: "1.2".into(), ..Default::default() };
    assert_eq!(compose_requirement(&b, &e).unwrap().suggests, "1.10");
}

#[test]
fn gather_accumulates_and_reports_conflicts() {
    let mut c1 = comp("a", "1");
    c1.cached_requires =
        vec![Require { uid: "shared".into(), equals_version: "1.0".into(), suggests: String::new() }];
    let mut c2 = comp("b", "1");
    c2.cached_requires =
        vec![Require { uid: "shared".into(), equals_version: String::new(), suggests: "2.0".into() }];

    let (reqs, ok) = gather_requirements_from_components(&[c1.clone(), c2.clone()]);
    assert!(ok);
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].equals_version, "1.0");

    // direct conflict
    let mut c3 = comp("c", "1");
    c3.cached_requires =
        vec![Require { uid: "shared".into(), equals_version: "9.9".into(), suggests: String::new() }];
    let (_, ok) = gather_requirements_from_components(&[c1.clone(), c3]);
    assert!(!ok);
}

#[test]
fn trivial_removals() {
    let mut dep = comp("org.lwjgl3", "3.1.2");
    dep.dependency_only = true;
    dep.cached_volatile = true;
    let mut kept = comp("kept", "1");
    kept.dependency_only = true;
    kept.cached_volatile = true;
    let reqs = vec![RequireEx { uid: "kept".into(), ..Default::default() }];
    let removals = get_trivial_removals(&[dep, kept.clone()], &reqs);
    assert_eq!(removals, vec!["org.lwjgl3".to_string()]);
}

#[test]
fn component_changes_decisions() {
    let mut changeable = comp("org.lwjgl3", "3.1.2");
    changeable.dependency_only = true;
    let index = vec![comp("net.minecraft", "1.20.1"), changeable];
    let input = vec![
        RequireEx { uid: "net.minecraft".into(), equals_version: "1.20.1".into(), ..Default::default() }, // Met
        RequireEx { uid: "new.mod".into(), equals_version: "2.0".into(), index_of_first_dependee: 4, ..Default::default() }, // Missing
        RequireEx { uid: "org.lwjgl3".into(), equals_version: "3.2.0".into(), ..Default::default() }, // differs, changeable
    ];
    let (to_add, to_change, ok) = get_trivial_component_changes(&index, &input);
    assert!(ok);
    assert_eq!(to_add.len(), 1);
    assert_eq!(to_add[0].uid, "new.mod");
    assert_eq!(to_add[0].index_of_first_dependee, 4);
    assert_eq!(to_change.len(), 1);
    assert_eq!(to_change[0].uid, "org.lwjgl3");

    // locked (custom) component with a different version fails the pass
    let mut locked = comp("net.minecraft", "1.20.1");
    locked.custom = true;
    // a require on the locked component itself with a different version
    let locked_req = RequireEx { uid: "net.minecraft".into(), equals_version: "3.2.0".into(), ..Default::default() };
    let (to_add, to_change, ok) = get_trivial_component_changes(&[locked], &[locked_req]);
    assert!(!ok); // LockedVersionNotSame
    assert!(to_add.is_empty());
    assert!(to_change.is_empty());
}

#[test]
fn version_decision_hack() {
    let comps = vec![comp("net.minecraft", "1.20.1"), comp("other", "x")];
    assert_eq!(
        decide_version_for_add(&RequireEx { uid: "org.lwjgl".into(), ..Default::default() }, &comps),
        "2.9.1"
    );
    assert_eq!(
        decide_version_for_add(&RequireEx { uid: "org.lwjgl3".into(), ..Default::default() }, &comps),
        "3.1.2"
    );
    assert_eq!(
        decide_version_for_add(&RequireEx { uid: "net.fabricmc.intermediary".into(), ..Default::default() }, &comps),
        "1.20.1"
    );
    assert_eq!(
        decide_version_for_add(&RequireEx { uid: "org.quiltmc.hashed".into(), ..Default::default() }, &comps),
        "1.20.1"
    );
    assert_eq!(decide_version_for_add(&RequireEx { uid: "unknown".into(), ..Default::default() }, &comps), "");
    // explicit equals/suggests win over the hack
    assert_eq!(
        decide_version_for_add(
            &RequireEx { uid: "org.lwjgl".into(), suggests: "3.2".into(), ..Default::default() },
            &comps
        ),
        "3.2"
    );
}

#[test]
fn finalize_propagates_problems() {
    let mut mc = comp("net.minecraft", "1.20.1");
    mc.add_problem(ProblemSeverity::Error, "broken".into());
    let mut loader = comp("net.fabricmc.fabric-loader", "0.14");
    loader.cached_requires =
        vec![Require { uid: "net.minecraft".into(), equals_version: "1.20.1".into(), suggests: String::new() }];
    let mut shader = comp("shaders", "1");
    shader.known_conflicts = vec!["net.fabricmc.fabric-loader".into()];

    let mut comps = vec![mc, loader, shader];
    finalize_components(&mut comps);

    assert!(
        comps[1].problems.iter().any(|(s, m)| *s == ProblemSeverity::Error && m.contains("has reported issues"))
    );
    assert!(comps[2]
        .problems
        .iter()
        .any(|(s, m)| *s == ProblemSeverity::Warning && m.contains("known to not work together")));

    // missing requirement with suggests fallback in the message
    let mut lonely = comp("lonely", "1");
    lonely.cached_requires =
        vec![Require { uid: "ghost".into(), equals_version: String::new(), suggests: "2.0".into() }];
    let mut comps = vec![lonely];
    finalize_components(&mut comps);
    assert!(comps[0]
        .problems
        .iter()
        .any(|(s, m)| *s == ProblemSeverity::Error && m.contains("is missing requirement ghost 2.0")));

    // equals mismatch error, suggests mismatch warning
    let mut a = comp("net.minecraft", "1.19");
    a.cached_requires = vec![
        Require { uid: "dep1".into(), equals_version: "2.0".into(), suggests: String::new() },
        Require { uid: "dep2".into(), equals_version: String::new(), suggests: "5.0".into() },
    ];
    let d1 = comp("dep1", "1.0");
    let d2 = comp("dep2", "4.0");
    let mut comps = vec![a, d1, d2];
    finalize_components(&mut comps);
    assert!(
        comps[0].problems.iter().any(|(s, m)| *s == ProblemSeverity::Error && m.contains("not the required version 2.0"))
    );
    assert!(comps[0]
        .problems
        .iter()
        .any(|(s, m)| *s == ProblemSeverity::Warning && m.contains("not the suggested version 5.0")));
}

#[test]
fn tree_linking() {
    // a requires c; c requires b -> linked(c) = [a (depends on c), b (c depends on it)]
    let mut a = comp("a", "1");
    a.cached_requires = vec![Require { uid: "c".into(), ..Default::default() }];
    let mut c = comp("c", "1");
    c.cached_requires = vec![Require { uid: "b".into(), ..Default::default() }];
    let b = comp("b", "1");
    let comps = vec![a, c, b];
    assert_eq!(collect_tree_linked("c", &comps), vec![0, 2]);
}

#[test]
fn update_actions_round() {
    let mut mc = comp("net.minecraft", "1.20.1");
    mc.name = "Minecraft".into();
    let mut l3 = comp("org.lwjgl3", "3.1.2");
    l3.cached_requires =
        vec![Require { uid: "net.minecraft".into(), equals_version: "1.19".into(), suggests: String::new() }];
    let comps = vec![mc, l3];

    // without an action set, nothing happens
    let (to_remove, added) = perform_update_actions_round(
        &mut comps.clone(),
        |_, _, _| None,
        |uid, ver| {
            if uid == "net.minecraft" && ver == "1.19" {
                vec![Require { uid: "org.lwjgl3".into(), ..Default::default() }]
            } else {
                vec![]
            }
        },
    );
    assert!(to_remove.is_empty() && !added);

    // ImportantChanged: the old requirement's component gets a Remove action
    let mut comps = comps.clone();
    comps[0].update_action = Some(UpdateAction::ImportantChanged { old_version: "1.19".into() });
    let (to_remove, added) = perform_update_actions_round(
        &mut comps,
        |_, _, _| None,
        |uid, ver| {
            if uid == "net.minecraft" && ver == "1.19" {
                vec![Require { uid: "org.lwjgl3".into(), ..Default::default() }]
            } else {
                vec![]
            }
        },
    );
    assert!(added);
    // C++ quirk: the linked-components pass runs AFTER the stale-dependency
    // pass, so the Remove action set on org.lwjgl3 is overwritten by
    // LatestRecommendedCompatible before anything is removed.
    assert!(to_remove.is_empty());
    assert!(comps[0].update_action.is_none()); // cleared after processing

    // a second round processes that action: no candidate -> problem
    let (to_remove, added) = perform_update_actions_round(&mut comps, |_, _, _| None, |_, _| vec![]);
    assert!(to_remove.is_empty());
    assert!(!added);
    assert!(comps[1]
        .problems
        .iter()
        .any(|(s, m)| m.contains("No compatible version of org.lwjgl3 found for Minecraft 1.20.1")));
}

#[test]
fn change_version_and_recommended_actions() {
    let mut a = comp("a", "1");
    a.update_action = Some(UpdateAction::ChangeVersion { target_version: "2".into() });
    let mut b = comp("b", "1");
    b.name = "B".into();
    b.update_action = Some(UpdateAction::LatestRecommendedCompatible {
        parent_uid: "a".into(),
        parent_name: "A".into(),
        version: "2".into(),
    });
    let mut comps = vec![a, b];
    let (to_remove, added) = perform_update_actions_round(
        &mut comps,
        |uid, _, _| if uid == "b" { Some("3.0".into()) } else { None },
        |_, _| vec![],
    );
    assert!(to_remove.is_empty());
    // C++ quirk: only ImportantChanged sets addedActions; plain version
    // changes/recommendations apply once and end the loop
    assert!(!added);
    assert_eq!(comps[0].version, "2"); // ChangeVersion applied
    assert_eq!(comps[1].version, "3.0"); // recommended applied
    assert!(comps.iter().all(|c| c.update_action.is_none()));
}

#[test]
fn remove_action_reports() {
    let mut a = comp("a", "1");
    a.update_action = Some(UpdateAction::Remove);
    let (to_remove, _) = perform_update_actions_round(&mut vec![a], |_, _, _| None, |_, _| vec![]);
    assert_eq!(to_remove, vec!["a".to_string()]);
}

#[test]
fn no_compatible_version_is_a_problem() {
    let mut b = comp("b", "1");
    b.name = "B".into();
    b.update_action = Some(UpdateAction::LatestRecommendedCompatible {
        parent_uid: "a".into(),
        parent_name: "A".into(),
        version: "2".into(),
    });
    let mut comps = vec![b];
    let _ = perform_update_actions_round(&mut comps, |_, _, _| None, |_, _| vec![]);
    assert!(comps[0]
        .problems
        .iter()
        .any(|(s, m)| *s == ProblemSeverity::Error && m.contains("No compatible version of B found for A 2")));
}
