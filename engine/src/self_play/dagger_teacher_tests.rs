//! DAgger-Lehrer (`PREREG_entity_search_generations.md` par.6): Abnahme 1
//! (Zugfolge mit und ohne Lehrer gleich) und die Form der Lehrer-Ziele.
//! Abnahme 2 (Stapelzug vor dem Aufhoeren) steht in `stack_stop_tests.rs`.
use super::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

fn champion_net() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
}

/// Suchkonfiguration mit gesuchter Startsetzung, damit auch der Start-Record
/// ein Lehrer-Ziel bekommt.
fn start_search_config() -> SearchConfig {
    let mut c = SearchConfig::from_env();
    c.start_by_search = 1;
    c
}

fn teacher_of(net: &Net, sims: u32) -> TeacherConfig<'_> {
    TeacherConfig {
        net,
        sims,
        search_config: start_search_config(),
        c_puct: crate::net_mcts::DEFAULT_C_PUCT,
        add_root_noise: true,
        deterministic: false,
    }
}

/// Eine Partie mit Wurzelrauschen und gesampelter Zugwahl (das Regime der
/// Erzeugung), Label-Strom AN wie im Rezept.
fn play(student: &Net, teacher: Option<TeacherConfig<'_>>, seed: u64) -> Vec<Value> {
    set_label_rng_split_for_test(Some(true));
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let (records, _x, _d) = play_net_self_play_game_with_teacher(
        student, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
        (seed % 2) as usize, "dagger_test", &mut rng, true, false, false, None, None, 0, seed, None,
        start_search_config(), false, None, DOME_DICE_LAST_ROUND_DEFAULT, teacher,
    );
    set_label_rng_split_for_test(None);
    assert!(!records.is_empty(), "Partie ohne Records");
    records
}

const LABEL_FIELDS: [&str; 10] = [
    "policy",
    "root_q",
    "root_win_p",
    "root_margin_mean",
    "root_margin_sq_mean",
    "root_child_q",
    "policy_target_valid",
    "fallback_random_action",
    "label_source",
    // par.4c: nur bei MOSAIC_RECORD_PLAYED_ACTION=1 vorhanden, ein Lehrer-Feld.
    "teacher_action",
];

fn strip_labels(records: &[Value]) -> Vec<Value> {
    records
        .iter()
        .map(|r| {
            let mut r = r.clone();
            let m = r.as_object_mut().expect("Record ist ein Objekt");
            for k in LABEL_FIELDS {
                m.remove(k);
            }
            r
        })
        .collect()
}

/// Drafting-Record: Maske ohne Tiling- und Start-Aktionen.
fn is_drafting_record(r: &Value) -> bool {
    let va = r["valid_actions"].as_array().expect("valid_actions");
    !va.is_empty()
        && va.iter().all(|a| {
            let t = a["type"].as_str().unwrap_or("");
            t != "tiling" && t != "use_chips" && t != "end_tiling" && a.get("is_start").is_none()
        })
}

/// Abnahme 1: Lehrer = zweites Laden desselben Netzes mit DOPPELTEN Sims.
/// Die Partie (Zustaende, Masken, Mondziele, Ergebnis, Bootstrap-Labels) ist
/// byte-gleich zur Partie ohne Lehrer; nur die Label-Felder unterscheiden
/// sich, und zwar tatsaechlich (16 statt 8 Sims aendern Ziele).
#[test]
fn teacher_does_not_change_the_game() {
    let student = champion_net();
    let teacher_net = champion_net();
    for seed in [51u64, 52] {
        let base = play(&student, None, seed);
        assert!(base.iter().all(|r| r.get("label_source").is_none()), "Bestand ohne label_source");
        let with = play(&student, Some(teacher_of(&teacher_net, 16)), seed);
        assert_eq!(with.len(), base.len(), "Seed {seed}: andere Record-Zahl");
        assert_eq!(strip_labels(&with), strip_labels(&base), "Seed {seed}: Lehrer veraendert die Partie");
        let mut teacher_records = 0usize;
        let mut differing = 0usize;
        for (w, b) in with.iter().zip(base.iter()) {
            let src = w["label_source"].as_str().expect("label_source auf jedem Record");
            if is_drafting_record(w) {
                assert_eq!(src, "teacher", "Seed {seed}: Drafting-Record ohne Lehrer-Ziel");
            }
            if src == "teacher" {
                teacher_records += 1;
                if w["policy"] != b["policy"] {
                    differing += 1;
                }
            } else {
                assert_eq!(src, "student");
                assert_eq!(w["policy"], b["policy"], "Seed {seed}: Schueler-Record mit fremdem Ziel");
            }
        }
        eprintln!(
            "[dagger_test] seed={seed} records={} teacher={teacher_records} policy_differs={differing}",
            with.len()
        );
        assert!(teacher_records > 50, "Seed {seed}: nur {teacher_records} Lehrer-Records");
        assert!(differing > 0, "Seed {seed}: Lehrer mit 16 Sims aendert kein einziges Ziel");
        assert!(
            with.iter().any(|r| r.get("start_by_search").is_some() && r["label_source"] == json!("teacher")),
            "Seed {seed}: gesuchte Startsetzung ohne Lehrer-Ziel"
        );
    }
}

/// par.10.15 (`MOSAIC_LABEL_DEFERRED`): vorgemerkte Lehrer-Suchen, NACH der
/// Partie ausgefuehrt und eingesetzt, ergeben dieselben Records wie die
/// Suche im Partie-Faden (Drafting und gesuchte Startsetzung).
#[test]
fn deferred_teacher_labels_equal_inline_labels() {
    let student = champion_net();
    let teacher_net = champion_net();
    for seed in [53u64, 54] {
        let inline = play(&student, Some(teacher_of(&teacher_net, 16)), seed);
        DEFERRED_TEACHER_JOBS.with(|c| *c.borrow_mut() = Some(Vec::new()));
        let mut deferred = play(&student, Some(teacher_of(&teacher_net, 16)), seed);
        let jobs = DEFERRED_TEACHER_JOBS.with(|c| c.borrow_mut().take()).expect("vorgemerkt");
        assert!(jobs.len() > 50, "Seed {seed}: nur {} vorgemerkte Suchen", jobs.len());
        assert!(jobs.iter().any(|j| matches!(j, TeacherJob::Start { .. })), "Seed {seed}: keine Start-Suche");
        let t = teacher_of(&teacher_net, 16);
        let mut applied = 0usize;
        for rec in deferred.iter_mut() {
            let m = rec.as_object_mut().expect("Record ist ein Objekt");
            if let Some(j) = m.get(TEACHER_JOB_KEY).and_then(|v| v.as_u64()) {
                set_label_rng_split_for_test(Some(true));
                let res = resolve_teacher_job(&t, &jobs[j as usize], seed);
                set_label_rng_split_for_test(None);
                apply_teacher_resolution(m, res);
                applied += 1;
            }
        }
        assert_eq!(applied, jobs.len(), "Seed {seed}: Platzhalter und Liste uneinig");
        assert_eq!(deferred, inline, "Seed {seed}: nachgelagerte Lehrer-Labels weichen ab");
    }
}

/// Jedes Lehrer-Ziel ist eine Verteilung (Summe 1, nichtnegativ) ueber
/// Aktionen aus der Maske des Records.
#[test]
fn teacher_policies_are_distributions_over_the_record_mask() {
    let student = champion_net();
    let teacher_net = champion_net();
    let records = play(&student, Some(teacher_of(&teacher_net, 16)), 61);
    let mut checked = 0usize;
    for r in records.iter().filter(|r| r["label_source"] == json!("teacher")) {
        let mask: Vec<&Value> = r["valid_actions"].as_array().expect("Maske").iter().collect();
        let pol = r["policy"].as_array().expect("Policy");
        assert!(!pol.is_empty());
        let mut sum = 0.0;
        for e in pol {
            let p = e["prob"].as_f64().expect("prob");
            assert!(p >= 0.0, "negative Wahrscheinlichkeit");
            sum += p;
            assert!(mask.contains(&&e["action"]), "Lehrer-Aktion ausserhalb der Maske: {}", e["action"]);
        }
        assert!((sum - 1.0).abs() < 1e-6, "Summe {sum}");
        checked += 1;
    }
    assert!(checked > 50, "nur {checked}");
}

#[test]
fn teacher_seed_distinguisher_is_unique() {
    let others: [(&str, u64); 12] = [
        ("LABEL_SEED_DISTINGUISHER", LABEL_SEED_DISTINGUISHER),
        ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
        ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
        ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
        ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
        ("DOME_DICE_SEED_DISTINGUISHER", DOME_DICE_SEED_DISTINGUISHER),
        ("DOME_DICE_SEARCH_SEED_DISTINGUISHER", DOME_DICE_SEARCH_SEED_DISTINGUISHER),
        ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
        ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
        (
            "ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER",
            crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER,
        ),
        ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
        ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
    ];
    for (name, v) in others {
        assert_ne!(TEACHER_SEED_DISTINGUISHER, v, "Lehrer-Distinguisher kollidiert mit {name}");
    }
}

#[test]
fn teacher_conflicts_and_width_check() {
    assert_eq!(teacher_conflict(false, false, false, true, true, true), None, "AUS: Bestand");
    assert!(teacher_conflict(false, true, false, false, false, false).is_some());
    assert!(teacher_conflict(false, false, true, false, false, false).is_some());
    assert_eq!(teacher_conflict(true, true, true, false, false, false), None);
    assert!(teacher_conflict(true, false, false, true, false, false).unwrap().contains("DOME_DICE"));
    assert!(teacher_conflict(true, false, false, false, true, false).unwrap().contains("EXCURSION"));
    assert!(teacher_conflict(true, false, false, false, false, true).unwrap().contains("PCR"));
    assert_eq!(teacher_model_path(), None, "Test laeuft ohne MOSAIC_LABEL_MODEL");
    assert_eq!(teacher_sims(), Ok(None), "Test laeuft ohne MOSAIC_LABEL_SIMS");
    // Breite: der 414er-Champion passt zu sich selbst, nicht zum 406er-Testnetz.
    let champ = champion_net();
    let narrow = Net::load_auto(crate::net::test_model_path("engine_test.onnx").to_str().unwrap())
        .expect("engine_test.onnx -- nie leer gruen");
    assert_eq!(teacher_width_conflict(&champ, &champion_net()), None);
    assert!(teacher_width_conflict(&champ, &narrow).is_some());
    assert!(teacher_width_conflict(&narrow, &champ).is_some());
}

// ── par.4c: MOSAIC_RECORD_PLAYED_ACTION (played_action / teacher_action) ──

/// Beide Felder aus einem Record entfernen (Vergleich gegen Knopf aus).
fn strip_played_teacher(records: &[Value]) -> Vec<Value> {
    records
        .iter()
        .map(|r| {
            let mut r = r.clone();
            let m = r.as_object_mut().expect("Record ist ein Objekt");
            m.remove("played_action");
            m.remove("teacher_action");
            r
        })
        .collect()
}

/// Partie mit gesetztem Test-Override (thread-lokal; `play` laeuft im
/// Test-Faden, kein Rayon-Pool dazwischen).
fn play_with_knob(student: &Net, teacher: Option<TeacherConfig<'_>>, seed: u64, on: bool) -> Vec<Value> {
    set_record_played_action_override_for_test(Some(on));
    let records = play(student, teacher, seed);
    set_record_played_action_override_for_test(None);
    records
}

/// Knopf AUS: kein Record traegt eines der Felder, und die Record-JSON ist
/// byte-gleich zu den Knopf-AN-Records nach Entfernen der beiden Felder --
/// das Mitschreiben aendert weder Zug noch Ziel noch RNG-Verbrauch. Mit und
/// ohne Lehrer.
#[test]
fn record_played_action_off_is_byte_identical_and_on_is_additive() {
    let student = champion_net();
    let teacher_net = champion_net();
    for (seed, with_teacher) in [(71u64, false), (72u64, true)] {
        let t = || if with_teacher { Some(teacher_of(&teacher_net, 16)) } else { None };
        let off = play_with_knob(&student, t(), seed, false);
        let on = play_with_knob(&student, t(), seed, true);
        assert!(
            off.iter().all(|r| r.get("played_action").is_none() && r.get("teacher_action").is_none()),
            "Seed {seed}: Knopf aus, aber Feld vorhanden"
        );
        assert_eq!(on.len(), off.len(), "Seed {seed}: andere Record-Zahl");
        let stripped = strip_played_teacher(&on);
        assert_eq!(
            serde_json::to_string(&stripped).unwrap(),
            serde_json::to_string(&off).unwrap(),
            "Seed {seed}: Knopf an veraendert mehr als die zwei Felder"
        );
        let played = on.iter().filter(|r| r.get("played_action").is_some()).count();
        assert!(played > 50, "Seed {seed}: nur {played} Records mit played_action");
        if with_teacher {
            assert!(
                on.iter().any(|r| r.get("teacher_action").is_some()),
                "Seed {seed}: Lehrer an, aber kein teacher_action"
            );
        } else {
            assert!(on.iter().all(|r| r.get("teacher_action").is_none()), "Seed {seed}: teacher_action ohne Lehrer");
        }
    }
}

/// Knopf AN: `played_action` steht auf JEDEM Drafting-Record der Schleife
/// (Maske ohne Tiling-/Start-Aktionen), nie auf Tiling- oder Start-Records,
/// und ist eine Aktion der Record-Maske; bei nur einer legalen Aktion genau
/// diese. `teacher_action` steht genau auf den Lehrer-Records mit mehr als
/// einer legalen Aktion und ist ebenfalls in der Maske.
///
/// GRENZE: ob `played_action` der ANGEWANDTE Zug ist, prueft dieser Test
/// nur fuer Ein-Aktions-Records; fuer echte Entscheide folgt es aus der
/// Bauform (berechnet aus `d.chosen` nach Rueckgabe-Streuung und Weg C,
/// unmittelbar vor dem Apply, in das `d.chosen` hineinbewegt wird).
#[test]
fn record_played_action_on_marks_drafting_records_with_mask_actions() {
    let student = champion_net();
    let teacher_net = champion_net();
    let on = play_with_knob(&student, Some(teacher_of(&teacher_net, 16)), 73, true);
    let (mut drafting, mut single, mut teacher_multi) = (0usize, 0usize, 0usize);
    for r in &on {
        let mask = r["valid_actions"].as_array().expect("valid_actions");
        if is_drafting_record(r) && r.get("dice_trigger").is_none() {
            drafting += 1;
            let pa = r.get("played_action").expect("Drafting-Record ohne played_action");
            assert!(mask.contains(pa), "played_action ausserhalb der Maske: {pa}");
            if mask.len() == 1 {
                single += 1;
                assert_eq!(pa, &mask[0], "Ein-Aktions-Record: played_action ist nicht die einzige Aktion");
            }
        } else {
            assert!(r.get("played_action").is_none(), "played_action auf Nicht-Drafting-Record");
        }
        let is_teacher = r["label_source"] == json!("teacher");
        if is_teacher && is_drafting_record(r) && mask.len() > 1 {
            teacher_multi += 1;
            let ta = r.get("teacher_action").expect("Lehrer-Record mit Entscheid ohne teacher_action");
            assert!(mask.contains(ta), "teacher_action ausserhalb der Maske: {ta}");
        } else {
            assert!(r.get("teacher_action").is_none(), "teacher_action ohne Lehrer-Entscheid");
        }
    }
    assert!(drafting > 50, "nur {drafting} Drafting-Records");
    assert!(single > 0, "kein Ein-Aktions-Record, Gegenprobe leer");
    assert!(teacher_multi > 50, "nur {teacher_multi} Lehrer-Entscheide");
}

/// `teacher_action` ist der Zug, den die Lehrer-Suche gespielt haette: der
/// erste Rueckgabewert derselben Suche (gleicher Strom aus
/// `game_seed ^ TEACHER_SEED_DISTINGUISHER` und Halbzug, gleiche Sims), und
/// die Policy des Labels ist die derselben Suche. Zusaetzlich: Knopf aus ->
/// `apply_teacher_label` schreibt kein Feld, Knopf an -> genau `chosen`;
/// derselbe Weg fuer den nachgelagerten Pfad (`apply_teacher_resolution`).
/// Zustaende aus Records rekonstruiert (`json_to_state`, verdeckter Bestand
/// neu gemischt) -- fuer den Vergleich gleichgueltig, Label und Referenz
/// rechnen auf DEMSELBEN Zustand.
#[test]
fn teacher_action_is_the_teacher_search_choice() {
    let student = champion_net();
    let teacher_net = champion_net();
    let t = teacher_of(&teacher_net, 16);
    let records = play(&student, None, 74);
    let mut recon_rng = StdRng::seed_from_u64(7);
    let mut checked = 0usize;
    for (i, r) in records.iter().enumerate() {
        if !is_drafting_record(r) || r["valid_actions"].as_array().map_or(0, |v| v.len()) < 2 {
            continue;
        }
        let Ok(state) = crate::serialize::json_to_state(&r["state"], &mut recon_rng) else { continue };
        if state.phase != Phase::Drafting {
            continue;
        }
        let mut st = state.clone();
        st.extended_action_nodes =
            [crate::net_mcts::net_supports_extended_action_nodes(t.net); crate::state::NUM_PLAYERS];
        st.stack_stop_node = [crate::net_mcts::net_supports_stack_stop_node(t.net); crate::state::NUM_PLAYERS];
        let actions = drafting_actions(&st);
        if actions.len() < 2 {
            continue;
        }
        let (game_seed, move_number) = (74u64, (i as u64) + 1);
        let label = teacher_drafting_label(&t, &st, &actions, game_seed, move_number);
        // Referenz: dieselbe Suche, nachgerechnet.
        let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
            game_seed ^ TEACHER_SEED_DISTINGUISHER,
            move_number,
        ));
        let sims = crate::net_mcts::round_adjusted_base_sims(&st, t.sims, &t.search_config);
        let (ref_chosen, ref_policy, ..) = crate::net_mcts::with_search_diagnostics_isolated(|| {
            net_drafting_policy_with_fallback_flag(
                t.net, &st, &actions, sims, t.c_puct, &mut rng, t.add_root_noise, t.deterministic,
                move_number, None, &t.search_config,
            )
        });
        assert_eq!(label.policy, ref_policy, "Label-Policy stammt nicht aus derselben Suche");
        assert_eq!(
            label.chosen,
            Some(action_to_env_dict(&st, &ref_chosen)),
            "teacher_action ist nicht der Suchzug des Lehrers"
        );
        // Schreiben: Knopf aus -> kein Feld, Knopf an -> genau `chosen`.
        set_record_played_action_override_for_test(Some(false));
        let mut m_off = Map::new();
        apply_teacher_label(&mut m_off, label.clone());
        assert!(m_off.get("teacher_action").is_none(), "Knopf aus, aber teacher_action");
        set_record_played_action_override_for_test(Some(true));
        let mut m_on = Map::new();
        apply_teacher_label(&mut m_on, label.clone());
        assert_eq!(m_on.get("teacher_action"), label.chosen.as_ref());
        // Nachgelagerter Pfad: ueber `apply_teacher_resolution` dasselbe Feld.
        let mut m_def = Map::new();
        m_def.insert(TEACHER_JOB_KEY.into(), json!(0));
        apply_teacher_resolution(&mut m_def, TeacherResolution::Drafting(label.clone()));
        set_record_played_action_override_for_test(None);
        assert_eq!(m_def, m_on, "nachgelagerter Pfad schreibt andere Felder");
        checked += 1;
        if checked >= 5 {
            break;
        }
    }
    assert!(checked >= 3, "nur {checked} rekonstruierbare Drafting-Entscheide");
}

/// Ein-Aktions-Entscheid: kein Lehrer-Zug (`chosen` = `None`), auch bei
/// Knopf an kein `teacher_action`.
#[test]
fn teacher_label_without_decision_has_no_chosen() {
    let label = TeacherLabel {
        policy: vec![json!({ "action": { "type": "pass" }, "prob": 1.0 })],
        root_q: None,
        root_win_p: None,
        root_margin: None,
        root_child_q: Vec::new(),
        fallback: false,
        chosen: None,
    };
    set_record_played_action_override_for_test(Some(true));
    let mut m = Map::new();
    apply_teacher_label(&mut m, label);
    set_record_played_action_override_for_test(None);
    assert!(m.get("teacher_action").is_none());
    assert_eq!(m["label_source"], json!("teacher"));
}

/// par.5d: der Lehrer ueberschreibt die Margin-Momente des Schuelers wie
/// `root_win_p` (entfernen, dann nur bei `Some` setzen); ohne Momente fehlen
/// beide Felder, mit Momenten stehen beide.
#[test]
fn teacher_label_replaces_root_margin_fields() {
    let label = |root_margin| TeacherLabel {
        policy: vec![json!({ "action": { "type": "pass" }, "prob": 1.0 })],
        root_q: Some(0.6),
        root_win_p: Some(0.55),
        root_margin,
        root_child_q: Vec::new(),
        fallback: false,
        chosen: None,
    };
    let mut m = Map::new();
    m.insert("root_margin_mean".into(), json!(9.0));
    m.insert("root_margin_sq_mean".into(), json!(90.0));
    apply_teacher_label(&mut m, label(None));
    assert!(m.get("root_margin_mean").is_none() && m.get("root_margin_sq_mean").is_none());
    assert_eq!(m["root_win_p"], json!(0.55));
    apply_teacher_label(&mut m, label(Some((-3.5, 20.25))));
    assert_eq!(m["root_margin_mean"], json!(-3.5));
    assert_eq!(m["root_margin_sq_mean"], json!(20.25));
    let mut fresh = Map::new();
    set_root_margin_fields(&mut fresh, None);
    assert!(fresh.is_empty(), "ohne Momente kein Feld");
}
