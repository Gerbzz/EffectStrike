//! End-to-end GUI smoke tests covering real EffectStrike workflows, zero dead controls,
//! theme/viewport layout invariants, document round-trips, Render Queue export, and keyboard walk.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use effectcraft_engine::project::ItemKind;
use effectcraft_engine::{Session, project};
use effectcraft_ui_egui::dock::PanelKind;
use effectcraft_ui_egui::theme::ThemeKind;
use effectcraft_ui_egui::{Dialog, EffectcraftApp};
use egui::{Event, Key, Modifiers, Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use serde_json::json;

fn rect_of(h: &Harness<'_, EffectcraftApp>, id: &str) -> Rect {
    let e = h.state().auto.find(id).unwrap_or_else(|| panic!("missing automation id `{id}`")).clone();
    Rect::from_min_size(pos2(e.rect[0], e.rect[1]), vec2(e.rect[2], e.rect[3]))
}

fn click_at(h: &mut Harness<'_, EffectcraftApp>, p: Pos2) {
    h.input_mut().events.push(Event::PointerMoved(p));
    h.input_mut().events.push(Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.input_mut().events.push(Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
}

fn click(h: &mut Harness<'_, EffectcraftApp>, id: &str) {
    let p = rect_of(h, id).center();
    click_at(h, p);
}

fn press_key(h: &mut Harness<'_, EffectcraftApp>, key: Key, modifiers: Modifiers) {
    h.input_mut().events.push(Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers });
    h.input_mut().events.push(Event::Key { key, physical_key: Some(key), pressed: false, repeat: false, modifiers });
    h.run_steps(2);
}

fn build_harness(session: Session, size: egui::Vec2, init: impl FnOnce(&mut EffectcraftApp)) -> Harness<'static, EffectcraftApp> {
    let mut app = EffectcraftApp::new(session);
    init(&mut app);
    let mut app = Some(app);
    let mut h = Harness::builder()
        .with_size(size)
        .with_context_setup(effectcraft_ui_egui::framework::install_headless)
        .build_eframe(move |_| app.take().expect("app"));
    h.run_steps(4);
    h
}

/// Flow 1: Zero dead controls & genuine functional wiring across Settings, Project clipboard,
/// Home chrome, Check for Updates, and upstream ArtCraft leak removal.
#[test]
fn e2e_zero_dead_controls_and_real_wiring() {
    // 1. Zero `live: false` stub checkboxes remain in Settings pages.
    let stubs: Vec<&str> = effectcraft_engine::prefs::pages()
        .into_iter()
        .flat_map(|p| p.items)
        .filter_map(|it| match it {
            effectcraft_engine::prefs::Item::Setting { key, live, .. } if !live => Some(key),
            _ => None,
        })
        .collect();
    assert!(stubs.is_empty(), "found non-live stub Settings items: {stubs:?}");

    // 2. HostFiles wires desktop folder picking for Settings > AI Agents `Browse…`.
    let picked_dir = std::env::temp_dir().join("effectstrike-e2e-agent-folder");
    let picked_str = picked_dir.to_string_lossy().to_string();
    let pick_calls = Rc::new(RefCell::new(0usize));
    let pick_calls_hook = pick_calls.clone();
    let answer = picked_str.clone();

    let mut s = effectcraft_host::session();
    s.execute("comp.new", json!({"name": "Main", "width": 320, "height": 180, "duration": 2})).unwrap();
    s.execute("layer.newSolid", json!({"name": "Plate", "color": "#4080c0"})).unwrap();
    let mut h = build_harness(s, vec2(1280.0, 800.0), move |app| {
        app.ui.start_screen = true;
        app.hooks.pick_folder = Some(Box::new(move || {
            *pick_calls_hook.borrow_mut() += 1;
            Some(answer.clone())
        }));
    });

    // 3. Home overlay hides all 16 editing tools & snapping, and omits upstream ArtCraft chrome.
    assert!(h.state().auto.find("tools.Selection").is_none(), "editing tools must be hidden on Home");
    assert!(h.state().auto.find("header.snapping").is_none(), "Snapping must be hidden on Home");
    assert!(h.state().auto.find("header.discord").is_none(), "upstream ArtCraft Discord pill must be removed");
    assert!(h.state().auto.find("home.help.discord").is_none(), "Home Discord link must be removed");
    assert!(h.state().auto.find("home.help.website").is_none(), "Home upstream EffectCraft link must be removed");
    assert!(h.state().auto.find("home.sibling.vectorcraft").is_none(), "More ArtCraft apps sibling pills must be removed");
    assert_eq!(h.state().auto.find("header.about").expect("header.about").label, "About EffectStrike");
    assert_eq!(h.state().auto.find("header.web").expect("header.web").label, "EffectStrike Project Page");

    // 3b. Zero upstream EffectCraft/ArtCraft commands leak into Command Palette / Shortcuts, and default shortcut preset is EffectStrike.
    assert_eq!(effectcraft_engine::shortcuts::DEFAULT_PRESET, "EffectStrike Default");
    let leaked_cmds: Vec<&str> = effectcraft_engine::command_specs()
        .iter()
        .filter(|c| {
            let l = c.label.to_ascii_lowercase();
            l.contains("effectcraft") || l.contains("artcraft")
        })
        .map(|c| c.id)
        .collect();
    assert!(leaked_cmds.is_empty(), "upstream EffectCraft/ArtCraft commands leaked into command_specs: {leaked_cmds:?}");

    // 4. Check for Updates opens releases page cleanly instead of showing a dead disabled toast.
    let ctx = h.ctx.clone();
    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "app.checkForUpdates", json!({})).unwrap();
    h.run_steps(2);
    assert!(
        !h.state().ui.status.contains("disabled"),
        "app.checkForUpdates should not show dead disabled toast: {:?}",
        h.state().ui.status
    );

    // 5. Clicking a workspace tab on Home dismisses Home into that workspace (never silently mutates hidden state).
    click(&mut h, "header.workspace.Default");
    assert!(!h.state().ui.start_screen, "clicking a workspace tab from Home must enter the editor workspace");
    assert!(h.state().auto.find("tools.Selection").is_some(), "editing tools reappear in editor");
    assert!(h.state().auto.find("header.snapping").is_some(), "Snapping reappears in editor");

    let solid_item = h
        .state()
        .session
        .project
        .items
        .values()
        .find(|it| matches!(it.kind, ItemKind::Solid(_)))
        .expect("solid item in project")
        .id;
    let folder = h.state_mut().session.execute("project.newFolder", json!({"name": "ClipTarget"})).unwrap()["item"].as_u64().unwrap();
    h.state_mut().ui.focused = PanelKind::Project;
    h.state_mut().session.state.project_selection = vec![solid_item];
    let layers_before = h.state().session.active_comp().unwrap().layers.len();

    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "edit.copy", json!({})).unwrap();
    h.state_mut().session.state.project_selection = vec![effectcraft_engine::project::ItemId(folder)];
    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "edit.paste", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(h.state().session.active_comp().unwrap().layers.len(), layers_before, "Project paste must not mutate timeline layers");
    let copied_in_folder = h
        .state()
        .session
        .project
        .items
        .values()
        .filter(|it| it.parent == Some(effectcraft_engine::project::ItemId(folder)))
        .count();
    assert_eq!(copied_in_folder, 1, "Copy/Paste in Project panel should duplicate item into target folder");

    // 6. Verify framework_files (HostFiles) services PickKind::Folder via hooks.pick_folder.
    h.state_mut().before_input(&ctx);
    let host = h.state().framework_host().clone();
    assert_eq!(host.app().name, "EffectStrike", "framework host identity must be EffectStrike");
    assert!(host.files().can_pick(), "desktop HostFiles must report can_pick() == true");
    let pick_id = host.files().pick(craft_host::PickRequest::folder("agents"));
    h.run_steps(2);
    assert_eq!(*pick_calls.borrow(), 1, "serve_framework_files should invoke hooks.pick_folder");
    match host.files().take_answer(pick_id) {
        Some(craft_host::Picked::Paths(paths)) => {
            assert_eq!(paths.len(), 1);
            assert_eq!(paths[0].to_string_lossy(), picked_str);
        }
        other => panic!("expected Picked::Paths([{picked_str}]), got {other:?}"),
    }
}

/// Flow 2: End-to-end Home -> Templates -> Learn -> Editor workflow across Dark, Darker & Light themes.
#[test]
fn e2e_home_to_editor_workflow_across_themes() {
    let s = effectcraft_host::session();
    let mut h = build_harness(s, vec2(1280.0, 800.0), |app| {
        app.ui.start_screen = true;
    });

    let ctx = h.ctx.clone();
    for kind in [ThemeKind::Dark, ThemeKind::Darker, ThemeKind::Light] {
        h.state_mut().set_theme(&ctx, kind);
        h.run_steps(3);
        click(&mut h, "home.tab.templates");
        assert!(h.state().auto.find("home.templates.saveCurrent").is_some(), "{kind:?}: templates tab visible");
        click(&mut h, "home.tab.learn");
        assert!(!h.state().auto.query("home.learn.").is_empty(), "{kind:?}: learn tutorials visible");
        click(&mut h, "home.tab.home");
        assert!(h.state().auto.find("home.app.newComp").is_some(), "{kind:?}: home new comp CTA visible");
        assert!(h.state().auto.find("home.file.openDemoProject").is_some(), "{kind:?}: home demo CTA visible");
    }

    // Open Demo Project from Home and confirm Home dismisses cleanly into the editor.
    h.state_mut().set_theme(&ctx, ThemeKind::Dark);
    h.run_steps(2);
    click(&mut h, "home.file.openDemoProject");
    h.run_steps(6);
    assert!(!h.state().ui.start_screen, "opening demo project must dismiss Home overlay");
    let demo_comp = h.state().session.active_comp().expect("demo project should open an active composition");
    let comp_name = &h.state().session.project.item(h.state().session.active_comp_id().unwrap()).unwrap().name;
    assert_eq!(comp_name, "EffectStrike Intro", "demo comp must use EffectStrike branding, not EffectCraft");
    assert!(demo_comp.layers.iter().any(|l| l.name == "EFFECTSTRIKE"), "demo title layer must be EFFECTSTRIKE");
    assert!(!demo_comp.layers.iter().any(|l| l.name.to_ascii_lowercase().contains("effectcraft")), "zero EffectCraft layers allowed");
    assert!(h.state().auto.find("viewer.comp").is_some(), "Composition viewer must render after dismissing Home");
    assert!(h.state().auto.find("timeline.toggleSwitchesModes").is_some(), "Timeline must render after dismissing Home");
}

/// Flow 3: Full document round-trip — create comp, add Solid + Text + Shape layers, apply
/// Gaussian Blur + expression + keyframes, save `.ecproj`, reload, and verify state & pixels match.
#[test]
fn e2e_document_round_trip_blur_expression_keyframes_save_reopen() {
    let mut s = effectcraft_host::session();
    s.prefs.auto_save.enabled = false;
    s.execute("comp.new", json!({"name": "SmokeRoundTrip", "width": 320, "height": 180, "frameRate": 30, "duration": 4})).unwrap();
    let solid = s.execute("layer.newSolid", json!({"name": "Backdrop", "color": "#2864d8", "width": 320, "height": 180})).unwrap()["layer"].as_u64().unwrap();
    let text = s.execute("layer.newText", json!({"name": "Title", "text": "EffectStrike"})).unwrap()["layer"].as_u64().unwrap();
    let shape = s.execute("layer.newShape", json!({"name": "Badge", "kind": "rect", "size": [100, 60]})).unwrap()["layer"].as_u64().unwrap();

    // Apply Gaussian Blur on the Shape layer and set Blurriness = 18.
    s.execute("layer.select", json!({"layers": [shape]})).unwrap();
    s.execute("effect.apply", json!({"effect": "Gaussian Blur"})).unwrap();
    let blur_uid = s
        .active_comp()
        .unwrap()
        .layer(project::LayerId(shape))
        .unwrap()
        .effects()
        .unwrap()
        .groups()
        .next()
        .unwrap()
        .props()
        .find(|p| p.name.contains("Blurriness"))
        .expect("Blurriness property")
        .uid;
    s.execute("prop.set", json!({"layer": shape, "prop": blur_uid, "value": 18.0})).unwrap();

    // Add Position keyframes + expression on Text layer and scrub to t = 1.0s.
    let pos_uid = s.active_comp().unwrap().layer(project::LayerId(text)).unwrap().transform().unwrap().get("position").unwrap().uid;
    s.execute("time.set", json!({"time": 0.0})).unwrap();
    s.execute("prop.addKey", json!({"layer": text, "prop": pos_uid, "time": 0.0, "value": [160.0, 90.0]})).unwrap();
    s.execute("prop.addKey", json!({"layer": text, "prop": pos_uid, "time": 2.0, "value": [220.0, 90.0]})).unwrap();
    s.execute("prop.setExpression", json!({"layer": text, "prop": pos_uid, "text": "value + [0, 20]", "enabled": true})).unwrap();
    s.execute("time.set", json!({"time": 1.0})).unwrap();

    let eval_before = s.execute("prop.get", json!({"layer": text, "prop": pos_uid})).unwrap();
    let cid = s.active_comp_id().unwrap();
    let img_before = s.render(cid, s.time(), effectcraft_engine::render::RenderOpts::default());

    // Save `.ecproj` to temp directory, clear session, reopen, and verify full parity.
    let tmp_dir = std::env::temp_dir().join(format!("effectstrike-e2e-rt-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let proj_path = tmp_dir.join("roundtrip.ecproj");
    s.execute("file.saveAs", json!({"path": proj_path.to_string_lossy()})).unwrap();
    assert!(proj_path.is_file(), "saved .ecproj file must exist on disk");

    let mut s2 = effectcraft_host::session();
    s2.prefs.auto_save.enabled = false;
    s2.execute("file.open", json!({"path": proj_path.to_string_lossy()})).unwrap();
    s2.execute("time.set", json!({"time": 1.0})).unwrap();

    let comp2 = s2.active_comp().expect("reopened comp");
    assert_eq!(comp2.layers.len(), 3, "Solid + Text + Shape must round-trip");
    assert!(comp2.layer(project::LayerId(solid)).is_some());
    assert!(comp2.layer(project::LayerId(text)).is_some());
    assert!(comp2.layer(project::LayerId(shape)).is_some());

    let eval_after = s2.execute("prop.get", json!({"layer": text, "prop": pos_uid})).unwrap();
    assert_eq!(eval_after["value"], eval_before["value"], "evaluated expression + keyframe at t=1s must match after reload");
    let blur_after = s2.execute("prop.get", json!({"layer": shape, "prop": blur_uid})).unwrap();
    assert_eq!(blur_after["value"], json!(18.0), "Gaussian Blur value must round-trip");

    let cid2 = s2.active_comp_id().unwrap();
    let img_after = s2.render(cid2, s2.time(), effectcraft_engine::render::RenderOpts::default());
    assert_eq!(img_after.width, img_before.width);
    assert_eq!(img_after.height, img_before.height);
    assert_eq!(img_after.data, img_before.data, "rendered pixels must match identically after save/reopen");

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

/// Flow 4: Render Queue export E2E smoke test — queue active comp from UI, render PNG frames to a
/// temp directory, and verify valid non-empty PNG output on disk without UI freeze.
#[test]
fn e2e_render_queue_export_png_round_trip() {
    let tmp_dir = std::env::temp_dir().join(format!("effectstrike-e2e-rq-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).unwrap();

    let mut s = effectcraft_host::session();
    s.prefs.auto_save.enabled = false;
    s.execute("comp.new", json!({"name": "ExportSmoke", "width": 160, "height": 90, "frameRate": 10, "duration": 0.3})).unwrap();
    s.execute("layer.newSolid", json!({"name": "Fill", "color": "#f97316", "width": 160, "height": 90})).unwrap();

    let out_pattern = tmp_dir.join("frame_[#####].png");
    let mut h = build_harness(s, vec2(1280.0, 800.0), |_| {});
    let ctx = h.ctx.clone();
    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "renderQueue.add", json!({"output": out_pattern.to_string_lossy(), "format": "png"})).unwrap();
    h.state_mut().show_panel(PanelKind::RenderQueue);
    h.run_steps(4);

    // Trigger Render via UI button and step frames until the background render completes.
    assert!(h.state().auto.find("renderQueue.render").is_some(), "Render button must be present in Render Queue");
    click(&mut h, "renderQueue.render");

    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        h.run_steps(1);
        let done = h
            .state()
            .session
            .project
            .render_queue
            .first()
            .is_some_and(|item| matches!(item.status, effectcraft_engine::project::render_queue::RenderStatus::Done));
        if done {
            break;
        }
        assert!(Instant::now() < deadline, "Render Queue export timed out; status={:?}", h.state().ui.status);
        std::thread::sleep(Duration::from_millis(10));
    }

    let pngs: Vec<_> = std::fs::read_dir(&tmp_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .collect();
    assert!(!pngs.is_empty(), "Render Queue export must produce PNG files on disk");
    for path in &pngs {
        let bytes = std::fs::read(path).unwrap();
        assert!(bytes.len() > 64, "exported PNG {} is unexpectedly tiny", path.display());
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "exported file {} must be a valid PNG", path.display());
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

/// Flow 5: Multi-viewport & multi-theme layout regression gate verifying zero toast overlap over
/// Timeline footer, zero CTI overlap over ruler upper label band, usable Preview height, and
/// unclipped Viewer bottom bar at 1024x768, 1280x800, and 1680x1020.
#[test]
fn e2e_layout_zero_toast_collision_and_clipping_across_viewports() {
    let mut s = effectcraft_host::session();
    s.execute("file.openDemoProject", json!({})).unwrap();
    let mut h = build_harness(s, vec2(1680.0, 1020.0), |_| {});

    let ctx = h.ctx.clone();
    for (w, h_px) in [(1024.0, 768.0), (1280.0, 800.0), (1680.0, 1020.0)] {
        h.set_size(vec2(w, h_px));
        for theme in [ThemeKind::Dark, ThemeKind::Darker, ThemeKind::Light] {
            h.state_mut().set_theme(&ctx, theme);
            h.state_mut().ui.status = "Gaussian Blur applied to Backdrop".into();
            h.run_steps(4);

            // 1. P0 blocker check: Status toast must NEVER intersect Timeline's Toggle Switches / Modes button.
            let toast = rect_of(&h, "toast");
            let toggle = rect_of(&h, "timeline.toggleSwitchesModes");
            assert!(
                !toast.intersects(toggle),
                "{w}x{h_px} {theme:?}: toast {toast:?} overlaps timeline.toggleSwitchesModes {toggle:?}"
            );

            // 2. P1 check: CTI handle must sit strictly below the ruler's upper 12pt label band (never covering 00:00f).
            let ruler = rect_of(&h, "timeline.ruler");
            let cti = rect_of(&h, "timeline.cti");
            assert!(
                cti.min.y >= ruler.min.y + 12.0,
                "{w}x{h_px} {theme:?}: CTI {cti:?} intrudes into ruler label band {ruler:?}"
            );

            // 3. P1 check: Preview panel default height must be usable (>= 150pt body, not old 46pt slot).
            let preview = rect_of(&h, "panel.Preview");
            assert!(
                preview.height() >= 150.0,
                "{w}x{h_px} {theme:?}: Preview body height {:.1} is too cramped",
                preview.height()
            );

            // 4. P1 check: Viewer bottom bar fits Show Snapshot cleanly at every viewport (including 1024x768) and Timecode at 1280+.
            let bar = rect_of(&h, "viewer.controls");
            let snap = rect_of(&h, "viewer.showSnapshot");
            assert!(
                snap.max.x <= bar.max.x + 0.5,
                "{w}x{h_px} {theme:?}: viewer Show Snapshot clipped (bar={bar:?}, showSnapshot={snap:?})"
            );
            if w >= 1280.0 {
                let tc = rect_of(&h, "viewer.timecode");
                assert!(
                    tc.max.x <= bar.max.x + 0.5,
                    "{w}x{h_px} {theme:?}: viewer timecode clipped (bar={bar:?}, timecode={tc:?})"
                );
            }
        }
    }
}

/// Flow 6: Keyboard-only navigation & Quick Apply walk without mouse input (zero panics, clean dialog open/close).
#[test]
fn e2e_keyboard_walk_home_editor_and_quick_apply() {
    let mut s = effectcraft_host::session();
    s.execute("file.openDemoProject", json!({})).unwrap();
    let mut h = build_harness(s, vec2(1280.0, 800.0), |app| {
        app.ui.start_screen = true;
    });

    // Tab through Home without panic.
    for _ in 0..8 {
        press_key(&mut h, Key::Tab, Modifiers::NONE);
    }

    // Dismiss Home, walk Workspace & open Quick Apply via keyboard command, type query, Escape to close.
    h.state_mut().ui.start_screen = false;
    h.run_steps(3);
    let ctx = h.ctx.clone();
    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "app.commandPalette", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(h.state().dialog, Some(Dialog::CommandPalette), "Quick Apply dialog must open");

    h.input_mut().events.push(Event::Text("Blur".into()));
    h.run_steps(2);
    press_key(&mut h, Key::ArrowDown, Modifiers::NONE);
    press_key(&mut h, Key::Escape, Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().dialog, None, "Escape must close Quick Apply cleanly");

    // Open About & Settings via commands and dismiss each with Escape.
    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "app.about", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(h.state().dialog, Some(Dialog::About));
    press_key(&mut h, Key::Escape, Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().dialog, None);

    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "app.settings", json!({"page": "general"})).unwrap();
    h.run_steps(2);
    assert_eq!(h.state().dialog, Some(Dialog::Settings));
    press_key(&mut h, Key::Escape, Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().dialog, None);

    // Tab walk across editor panels.
    for _ in 0..12 {
        press_key(&mut h, Key::Tab, Modifiers::NONE);
    }
    let _ = Arc::strong_count(&h.state().session.project);
}

/// Flow 7: Learn tutorial copy matches Strike Orange theme & host platform shortcuts, and
/// Keyboard Shortcuts dialog opens cleanly across themes without upstream brand leaks.
#[test]
fn e2e_learn_copy_and_shortcuts_dialog() {
    let tutorials = effectcraft_engine::learn::tutorials();
    let title_tut = tutorials.iter().find(|t| t.id == "animate-title").expect("animate-title tutorial");
    let step1 = &title_tut.steps[0].text;
    if cfg!(target_os = "macos") {
        assert!(step1.contains("(Cmd+N)"), "macOS tutorial should cite Cmd+N: {step1}");
    } else {
        assert!(step1.contains("(Ctrl+N)"), "Windows/Linux tutorial should cite Ctrl+N: {step1}");
        assert!(!step1.contains("Cmd+N"), "Windows/Linux tutorial must not hardcode Cmd+N: {step1}");
    }
    for tut in &tutorials {
        for st in &tut.steps {
            let lower = st.text.to_ascii_lowercase();
            assert!(!lower.contains("turns blue"), "stale blue stopwatch copy in {}: {}", tut.id, st.text);
            assert!(!lower.contains("blue current-time"), "stale blue CTI copy in {}: {}", tut.id, st.text);
        }
    }

    let s = effectcraft_host::session();
    let mut h = build_harness(s, vec2(1280.0, 800.0), |_| {});
    let ctx = h.ctx.clone();
    effectcraft_ui_egui::menus::invoke(h.state_mut(), &ctx, "app.keyboardShortcuts", json!({})).unwrap();
    h.run_steps(4);
    assert_eq!(h.state().dialog, Some(Dialog::Shortcuts));
    assert!(h.state().auto.find("shortcuts.search").is_some(), "Keyboard Shortcuts search input visible");
    assert!(h.state().auto.find("shortcuts.close").is_some(), "Keyboard Shortcuts OK button visible");
    press_key(&mut h, Key::Escape, Modifiers::NONE);
    h.run_steps(2);
    assert_eq!(h.state().dialog, None);
}
