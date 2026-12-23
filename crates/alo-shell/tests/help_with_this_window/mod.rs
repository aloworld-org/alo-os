//! **Asking about a window in its own panel**, on a real client's window:
//! reaching the field asks nothing and opens no other window; Enter reads the
//! window at that moment and asks once; AI off, Escape, an empty field and a
//! window that has gone each ask nothing.
//!
//! The window is a real `xdg_toplevel` on its own connection, titled and
//! named the way an editor names itself, so the title and identifier that
//! would travel to alo are the ones the protocol carried — not a fixture's.
//! What is not here is the agent: what crosses the socket is held by
//! `what_a_person_asked_goes_to_the_agent`'s own tests and `alo-agent`'s.
//! Keys are given as the field's own [`AFieldKey`]s, after the seat's layout;
//! which symbol is which key is `a_key_reaches_the_window_field`'s unit tests.

#![expect(
    clippy::panic,
    reason = "in a test, a panic names the fixture that did not hold"
)]

use super::support::{Application, Fixture};
use alo_shell::the_window_panels_field::{AFieldKey, WhatTheFieldDid};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

/// The windows on the screen, as the compositor holds them.
fn on_the_screen(f: &Fixture) -> Vec<WlSurface> {
    f.backend(|s| s.mapped_surfaces().cloned().collect())
}

/// A window titled `title`, of `app_id`, on a connection of its own, and the
/// compositor's handle on it.
fn a_window(f: &Fixture, title: &str, app_id: &str) -> (Application, WlSurface) {
    let before = on_the_screen(f);
    let mut app = Application::new(f);
    app.toplevel.set_title(title.to_owned());
    app.toplevel.set_app_id(app_id.to_owned());
    app.configure();
    app.attach();
    // Give the real client enough visible space for an in-window composer.
    assert!(app.set_a_viewport_destination(560, 340));
    app.sync();
    let new: Vec<WlSurface> = on_the_screen(f)
        .into_iter()
        .filter(|surface| !before.contains(surface))
        .collect();
    match new.as_slice() {
        [one] => (app, one.clone()),
        other => panic!("expected one new window, found {}", other.len()),
    }
}

/// Type `words` into the field, then press `key`: what the last key did.
fn type_and_press(f: &Fixture, words: &'static str, key: AFieldKey) -> WhatTheFieldDid {
    f.backend(move |s| {
        for letter in words.chars() {
            drop(s.a_key_reached_the_window_field(AFieldKey::Letter(letter)));
        }
        s.a_key_reached_the_window_field(key)
    })
}

/// The field reached on this window, with alo allowed to be asked.
fn the_field_reached(f: &Fixture, root: &WlSurface) -> bool {
    let root = root.clone();
    f.backend(move |s| {
        s.alo_may_be_asked(true);
        s.help_with_this_window(&root)
    })
}

/// **Reaching the field asks nothing and opens no other window**; Enter asks
/// once, about that window as it read when the person pressed it — and starts
/// no application, whatever the words match.
#[test]
fn reaching_asks_nothing_and_enter_carries_the_window_read_then() {
    let f = Fixture::keyboard();
    let (mut notes, root) = a_window(&f, "The next chapter", "org.gnome.TextEditor");
    assert!(
        the_field_reached(&f, &root),
        "the field could not be reached"
    );
    let (whose, launcher, asked, about) = f.backend(|s| {
        (
            s.whose_window_field_has_the_keyboard(),
            s.composer().has_the_keyboard(),
            s.take_what_was_asked_of_alo().len(),
            s.take_what_was_asked_about_a_window().len(),
        )
    });
    assert_eq!(
        whose.as_ref(),
        Some(&root),
        "the field has not the keyboard"
    );
    assert!(
        !launcher,
        "the launcher opened: another window, not the panel"
    );
    assert_eq!((asked, about), (0, 0), "reaching the field asked something");

    // **Read when sent, not when reached**: the title the person sees at Enter.
    notes
        .toplevel
        .set_title("The next chapter, revised".to_owned());
    notes.sync();
    let _ = type_and_press(&f, "text editor", AFieldKey::Send);
    let (about, plain, starting, whose, typed) = f.backend(|s| {
        let root = s.mapped_surfaces().next().cloned();
        (
            s.take_what_was_asked_about_a_window(),
            s.take_what_was_asked_of_alo(),
            s.how_many_are_waiting_to_start(),
            s.whose_window_field_has_the_keyboard(),
            root.and_then(|root| {
                s.what_is_typed_in_the_window_field(&root)
                    .map(|it| it.typed.to_owned())
            }),
        )
    });
    assert!(plain.is_empty(), "the request lost its window");
    assert!(
        starting == 0,
        "a request about a window started an application"
    );
    match about.as_slice() {
        [one] => {
            assert_eq!(one.request, "text editor");
            assert_eq!(one.window.title(), "The next chapter, revised");
            assert_eq!(one.window.application(), "org.gnome.TextEditor");
            assert_eq!(one.surface, root);
        }
        other => panic!("one Enter asked {} times", other.len()),
    }
    assert!(whose.is_none(), "the field kept the keyboard after sending");
    assert!(
        typed.is_none_or(|it| it.is_empty()),
        "the request stayed in the field, to be sent twice"
    );
}

/// **An empty field sends nothing**, and Enter on spaces sends nothing.
#[test]
fn an_empty_field_sends_nothing() {
    let f = Fixture::keyboard();
    let (_notes, root) = a_window(&f, "The next chapter", "org.gnome.TextEditor");
    assert!(the_field_reached(&f, &root));
    assert_eq!(
        type_and_press(&f, "", AFieldKey::Send),
        WhatTheFieldDid::Nothing
    );
    assert_eq!(
        type_and_press(&f, "   ", AFieldKey::Send),
        WhatTheFieldDid::Nothing
    );
    assert!(
        f.backend(|s| s.take_what_was_asked_about_a_window())
            .is_empty()
    );
}

/// **AI set to *Not at all* offers no field**, and switching it off while a
/// person is typing lets the words go, asking nothing.
#[test]
fn with_ai_off_there_is_no_field_and_typing_asks_nothing() {
    let f = Fixture::keyboard();
    let (_notes, root) = a_window(&f, "The next chapter", "org.gnome.TextEditor");
    let refused = {
        let root = root.clone();
        f.backend(move |s| {
            s.alo_may_be_asked(false);
            s.help_with_this_window(&root)
        })
    };
    assert!(!refused, "the field was reached with AI off");

    assert!(the_field_reached(&f, &root));
    let _ = type_and_press(&f, "summ", AFieldKey::Nothing);
    f.backend(|s| s.alo_may_be_asked(false));
    let did = type_and_press(&f, "arise", AFieldKey::Send);
    let about = f.backend(|s| s.take_what_was_asked_about_a_window());
    assert_eq!(did, WhatTheFieldDid::Nothing);
    assert!(about.is_empty(), "a window went to alo with AI off");
}

/// **Escape clears the words, then closes the panel**, and asks nothing.
#[test]
fn escape_clears_then_closes_and_asks_nothing() {
    let f = Fixture::keyboard();
    let (_notes, root) = a_window(&f, "The next chapter", "org.gnome.TextEditor");
    assert!(the_field_reached(&f, &root));
    assert_eq!(
        type_and_press(&f, "summarise", AFieldKey::Escape),
        WhatTheFieldDid::ItChanged
    );
    let still = f.backend(|s| s.whose_window_field_has_the_keyboard());
    assert!(still.is_some(), "the first Escape closed the panel");
    assert_eq!(
        type_and_press(&f, "", AFieldKey::Escape),
        WhatTheFieldDid::CloseThePanel
    );
    let (about, plain, whose) = f.backend(|s| {
        (
            s.take_what_was_asked_about_a_window(),
            s.take_what_was_asked_of_alo(),
            s.whose_window_field_has_the_keyboard(),
        )
    });
    assert!(about.is_empty() && plain.is_empty(), "Escape asked alo");
    assert!(whose.is_none(), "the panel stayed open");
}

/// **Up leaves the field and keeps the words**; Down comes back to them.
#[test]
fn up_leaves_the_field_and_keeps_the_words() {
    let f = Fixture::keyboard();
    let (_notes, root) = a_window(&f, "The next chapter", "org.gnome.TextEditor");
    assert!(the_field_reached(&f, &root));
    let _ = type_and_press(&f, "summarise", AFieldKey::Up);
    let (whose, open) = f.backend(|s| {
        (
            s.whose_window_field_has_the_keyboard(),
            s.a_windows_band_is_taking_the_keys(),
        )
    });
    assert!(whose.is_none(), "Up did not leave the field");
    assert!(open, "Up closed the panel");
    let typed = {
        let root = root.clone();
        f.backend(move |s| {
            s.what_is_typed_in_the_window_field(&root)
                .map(|it| it.typed.to_owned())
        })
    };
    assert_eq!(typed.as_deref(), Some("summarise"), "Up lost the words");
}

/// **A window that closes before Enter asks nothing**: no request leaves
/// without the window it was about.
#[test]
fn a_window_that_closes_before_enter_asks_nothing() {
    let f = Fixture::keyboard();
    let (notes, root) = a_window(&f, "The next chapter", "org.gnome.TextEditor");
    assert!(the_field_reached(&f, &root));
    let _ = type_and_press(&f, "summarise", AFieldKey::Nothing);
    drop(notes);
    // Until the compositor has seen the client go.
    for _ in 0..200 {
        if on_the_screen(&f).is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let did = type_and_press(&f, "", AFieldKey::Send);
    let (about, plain) = f.backend(|s| {
        (
            s.take_what_was_asked_about_a_window(),
            s.take_what_was_asked_of_alo(),
        )
    });
    assert_eq!(did, WhatTheFieldDid::Nothing);
    assert!(
        about.is_empty(),
        "a request went about a window that had gone"
    );
    assert!(plain.is_empty(), "the request left without its window");
}

/// Clicking the arrow submits only the focused field, once, just like Enter.
#[test]
fn the_arrow_sends_only_the_question_for_this_window() -> Result<(), Box<dyn std::error::Error>> {
    use smithay::backend::input::ButtonState;
    let f = Fixture::keyboard();
    let (_notes, root) = a_window(&f, "Notes", "org.gnome.TextEditor");
    f.backend(|s| s.enable_pointer())?;
    f.render((1152, 864), false, 1)?;
    assert!(the_field_reached(&f, &root));
    let target = root.clone();
    let row = f
        .backend(move |s| {
            s.the_open_panel(&target)
                .map(|(_, menu)| menu)
                .and_then(|menu| {
                    menu.rows
                        .into_iter()
                        .find(|r| r.does == alo_shell::WhatARowDoes::HelpWithThisWindow)
                })
        })
        .ok_or("missing Ask field")?
        .row;
    let click = |offset: i32| {
        f.backend(move |s| {
            s.pointer_motion(
                f64::from(row.loc.x + row.size.w - offset),
                f64::from(row.loc.y + row.size.h / 2),
                2,
            )?;
            s.pointer_button(0x110, ButtonState::Pressed, 3)?;
            s.pointer_button(0x110, ButtonState::Released, 4)?;
            Ok::<(), alo_shell::InputError>(())
        })
    };
    click(26)?;
    assert!(
        f.backend(|s| s.take_what_was_asked_about_a_window())
            .is_empty()
    );
    let _ = type_and_press(&f, "Summarise", AFieldKey::End);
    click(100)?;
    assert!(
        f.backend(|s| s.take_what_was_asked_about_a_window())
            .is_empty()
    );
    click(26)?;
    let sent = f.backend(|s| s.take_what_was_asked_about_a_window());
    assert_eq!(sent.len(), 1);
    let one = sent.first().ok_or("nothing sent")?;
    assert_eq!(one.request, "Summarise");
    assert_eq!(one.surface, root);
    click(26)?;
    assert!(
        f.backend(|s| s.take_what_was_asked_about_a_window())
            .is_empty()
    );
    Ok(())
}

/// GTK 3 and XDG clients can both hand the title bar to alo. Merely
/// advertising a protocol must not hide a custom header's window actions.
#[test]
fn both_decoration_protocols_and_window_actions_are_available_without_hover() {
    let f = Fixture::keyboard();
    let (app, root) = a_window(&f, "Calculator", "org.example.CustomHeader");
    assert!(app.was_offered("org_kde_kwin_server_decoration_manager"));
    assert!(app.was_offered("zxdg_decoration_manager_v1"));
    f.backend(move |s| {
        assert!(s.is_this_windows_edge_revealed(&root));
        s.the_window_controls_are(alo_appearance::WindowControls::WhenApproached);
        assert!(!s.is_this_windows_edge_revealed(&root));
    });
}

/// Client content stays beside the conversation. Send releases typing but keeps the column.
#[test]
fn the_side_panel_survives_send_and_collapses_without_sending()
-> Result<(), Box<dyn std::error::Error>> {
    use smithay::backend::input::ButtonState;
    let f = Fixture::keyboard();
    let (_notes, root) = a_window(&f, "Friday", "org.gnome.TextEditor");
    f.backend(|s| s.enable_pointer())?;
    f.render((1280, 864), false, 1)?;
    assert!(the_field_reached(&f, &root));
    let target = root.clone();
    let (outer, side, client) = f
        .backend(move |s| {
            let (edge, menu) = s.the_open_panel(&target)?;
            Some((
                edge.client,
                menu.panel,
                alo_shell::where_a_window_is(&target),
            ))
        })
        .ok_or("missing attached panel")?;
    assert_eq!(side.loc.x, client.loc.x + client.size.w);
    assert_eq!(outer.size.w, client.size.w + side.size.w);
    assert_eq!(side.size.h, client.size.h);
    assert!(side.size.w >= 268);
    let _ = type_and_press(&f, "Draft a note", AFieldKey::Send);
    let target = root.clone();
    f.backend(move |s| {
        assert_eq!(s.take_what_was_asked_about_a_window().len(), 1);
        assert!(s.whose_window_field_has_the_keyboard().is_none());
        assert_eq!(s.the_open_panel(&target).map(|p| p.1.panel), Some(side));
    });
    f.render((1280, 864), false, 2)?;
    f.backend(move |s| {
        s.pointer_motion(
            f64::from(side.loc.x + side.size.w - 24),
            f64::from(side.loc.y + 24),
            3,
        )?;
        s.pointer_button(0x110, ButtonState::Pressed, 4)?;
        s.pointer_button(0x110, ButtonState::Released, 5)?;
        assert_eq!(
            s.the_open_panel(&root).map(|p| p.0.client.size.w),
            Some(client.size.w)
        );
        assert!(s.take_what_was_asked_about_a_window().is_empty());
        Ok::<(), alo_shell::InputError>(())
    })?;
    Ok(())
}

/// Both visible mascot targets lead to one column and neither submits a request.
#[test]
fn the_header_and_controller_mascots_share_the_same_column()
-> Result<(), Box<dyn std::error::Error>> {
    use smithay::backend::input::ButtonState;
    let f = Fixture::keyboard();
    let (_app, root) = a_window(&f, "Friday", "org.gnome.TextEditor");
    f.backend(|s| s.enable_pointer())?;
    f.focus(Some(0))?;
    f.render((1280, 864), false, 1)?;
    let target = root.clone();
    f.backend(move |s| {
        s.alo_may_be_asked(true);
        s.place_window(&target, (90, 140))
    })?;
    let panel = || {
        let target = root.clone();
        f.backend(move |s| s.the_open_panel(&target))
            .ok_or("missing window")
    };
    let click = |x: i32, y: i32| {
        f.backend(move |s| {
            s.pointer_motion(f64::from(x), f64::from(y), 3)?;
            s.pointer_button(0x110, ButtonState::Pressed, 4)?;
            s.pointer_button(0x110, ButtonState::Released, 5)?;
            Ok::<(), alo_shell::InputError>(())
        })
    };
    let mascot = |edge: alo_shell::WindowEdge| {
        let right = if edge.title.is_some() {
            edge.title_room + alo_shell::THE_TITLE_STARTS_AT
        } else {
            edge.drag.size.w - 6
        };
        click(
            edge.strip.loc.x + right - 22,
            edge.strip.loc.y + edge.strip.size.h / 2,
        )
    };
    let (edge, layout) = panel()?;
    let button = edge
        .the_control(alo_shell::OnTheEdge::WindowActions)
        .ok_or("missing controls")?
        .target;
    mascot(edge)?;
    let (wide, attached) = panel()?;
    assert_eq!(
        f.backend(|s| s.whose_window_field_has_the_keyboard()),
        Some(root.clone())
    );
    assert_eq!(attached.panel.loc.x, 650);
    mascot(wide)?;
    assert!(
        f.backend(|s| s.whose_window_field_has_the_keyboard())
            .is_none()
    );
    click(button.loc.x + 20, button.loc.y + 20)?;
    f.backend(|s| s.meet_what_was_pressed_on_an_edge());
    let ask = layout
        .rows
        .iter()
        .find(|row| row.does == alo_shell::WhatARowDoes::HelpWithThisWindow)
        .ok_or("missing ask row")?
        .row;
    click(ask.loc.x + 22, ask.loc.y + 22)?;
    assert_eq!(panel()?.1.panel, attached.panel);
    // Drag away from the editor, shrinking the side without covering the client.
    let side = attached.panel;
    f.backend(move |s| {
        let y = f64::from(side.loc.y + 100);
        s.pointer_motion(f64::from(side.loc.x + 2), y, 6)?;
        s.pointer_button(0x110, ButtonState::Pressed, 7)?;
        s.pointer_motion(f64::from(side.loc.x + 50), y, 8)?;
        s.pointer_button(0x110, ButtonState::Released, 9)?;
        Ok::<(), alo_shell::InputError>(())
    })?;
    let resized = panel()?.1.panel;
    assert_eq!(resized.size.w, side.size.w - 50);
    assert!(resized.loc.x >= side.loc.x);
    assert_eq!(
        f.backend(|s| s.whose_window_field_has_the_keyboard()),
        Some(root.clone())
    );
    f.backend(|s| s.alo_may_be_asked(false));
    assert_eq!(panel()?.0.client.size.w, 560);
    assert!(
        f.backend(|s| s.whose_window_field_has_the_keyboard())
            .is_none()
    );
    assert!(
        f.backend(|s| s.take_what_was_asked_about_a_window())
            .is_empty()
    );
    Ok(())
}
