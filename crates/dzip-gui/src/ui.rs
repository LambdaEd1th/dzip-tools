//! Shared Native Shell hierarchy for the archive manager.
use crate::{
    app_i18n, icons::IconName as I, model::WorkspacePage, preferences, runtime::Workspace,
    widgets::*, workspace_ui,
};
use nsh_core::prelude::*;
mod dialogs;
pub(crate) use dialogs::{dialog_frame, header as dialog_header, panel as dialog_panel};

#[derive(Clone, Copy)]
struct Shell {
    ws: Workspace,
    theme: Signal<Appearance>,
    selected_theme_radio: ElementRef,
    settings: Signal<bool>,
    logs: Signal<bool>,
    settings_opener: ElementRef,
    logs_opener: ElementRef,
}

pub(crate) fn shell() -> impl IntoElement {
    app_i18n::initialize();
    let theme = match preferences::read_theme().as_deref() {
        Some("light") => Appearance::Light,
        Some("dark") => Appearance::Dark,
        _ => Appearance::System,
    };
    if theme != Appearance::System {
        after_answer(move || set_color_scheme(theme));
    }
    let ws = Workspace::new();
    let s = Shell {
        ws,
        theme: signal(theme),
        selected_theme_radio: element_ref(),
        settings: signal(false),
        logs: signal(false),
        settings_opener: element_ref(),
        logs_opener: element_ref(),
    };
    // Changing appearance rebuilds the palette and its dialog. Keep the
    // selected radio focused so NSH can handle the next arrow key too.
    let previous_theme = stored(theme);
    effect(move || {
        let current = s.theme.get();
        if previous_theme.replace(current) != current && s.settings.get_untracked() {
            after_answer(move || s.selected_theme_radio.focus());
        }
    });
    // On the Web host, dismissing an inner Dialog while another remains
    // does not restore the opener. Return focus after the modal is removed.
    for (shown, opener) in [(s.settings, s.settings_opener), (s.logs, s.logs_opener)] {
        let was_open = stored(false);
        effect(move || {
            let open = shown.get();
            if was_open.replace(open) && !open {
                after_answer(move || opener.focus());
            }
        });
    }
    ws.attach_drop(view().flex_1().min_h(px(0.)).child(dynamic(move || {
        let viewport = window();
        let p = Palette::new(match s.theme.get() {
            Appearance::Dark => true,
            Appearance::Light => false,
            _ => dark(),
        });
        layout(s, p, viewport.width.0, viewport.height.0)
    })))
}

const PHONE: f32 = 720.;
const MOBILE_NAV: f32 = 76.;

impl Shell {
    fn set_theme(self, theme: Appearance) {
        let code = match theme {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
            _ => "system",
        };
        if let Err(error) = preferences::save_theme(code) {
            crate::session_log::event!(log::Level::Error, "{error}");
        }
        set_color_scheme(theme);
        self.theme.set(theme);
    }
}

fn layout(s: Shell, p: Palette, w: f32, h: f32) -> View {
    let ws = s.ws;
    let phone = w < PHONE;
    let bar = if phone { 64. } else { 84. };
    let margin = if phone { 12. } else { 22. };
    let height = (h - bar - if phone { MOBILE_NAV } else { margin }).max(0.);
    let width = (w - margin * 2.).clamp(0., 1540.);
    let mut root = view()
        .flex_1()
        .min_h(px(0.))
        .overflow_hidden()
        .bg(rgb(p.page))
        .child(app_bar(s, p, phone).h(px(bar)))
        .child(dynamic(move || {
            // Recreate the scroll container only on a page change, not while
            // searching or renaming a file.
            let page = ws.page.get();
            scroll().flex_1().min_h(px(0.)).child(
                view()
                    .w_full()
                    .max_w(px(1540. + margin * 2.))
                    .self_center()
                    .px(px(margin))
                    .pb(px(if phone { 0. } else { margin }))
                    .label(t!(if page == WorkspacePage::Editor {
                        "page-archive-editor"
                    } else {
                        "page-archive-manager"
                    }))
                    .child(dynamic(move || match page {
                        WorkspacePage::Editor => workspace_ui::editor(ws, p, width, height),
                        WorkspacePage::Browse if ws.archive.with(Option::is_some) => {
                            workspace_ui::browser(ws, p, width, height)
                        }
                        WorkspacePage::Browse => home(ws, p, width, height),
                    })),
            )
        }));
    if phone {
        root = root.child(navigation(ws, p, true).h(px(MOBILE_NAV)));
    }
    root.child(dynamic(move || {
        ws.dragging.get().then(|| drop_target(ws, p))
    }))
    .child(dynamic(move || ws.busy.get().map(|msg| progress(p, msg))))
    .child(dynamic(move || {
        ws.toast.get().map(|(ok, msg)| snackbar(ws, p, w, ok, msg))
    }))
    .child(dynamic(move || {
        s.settings.get().then(|| dialogs::settings(s, p, w, h))
    }))
    .child(dynamic(move || {
        s.logs.get().then(|| dialogs::logs(s, p, w, h))
    }))
}

fn app_bar(s: Shell, p: Palette, phone: bool) -> View {
    let mut bar = row()
        .flex_shrink_0()
        .px(px(if phone { 14. } else { 28. }))
        .child(
            row()
                .flex_1()
                .gap(px(10.))
                .child(crate::icons::artwork(
                    include_str!("icons/brand.svg"),
                    if phone { 34. } else { 42. },
                    if phone { 34. } else { 42. },
                ))
                .child(
                    label("Dzip Archive", if phone { 20. } else { 23. }, 660, p.ink)
                        .letter_spacing(px(-0.45))
                        .truncate(),
                ),
        );
    if !phone {
        bar = bar.child(navigation(s.ws, p, false));
    }
    let mut actions = row().gap(px(4.)).justify_end();
    if !phone {
        actions = actions.flex_1();
    }
    let next = if p.dark {
        Appearance::Light
    } else {
        Appearance::Dark
    };
    bar.child(
        actions
            .child(icon_button(
                p,
                t!(if p.dark {
                    "appearance-light"
                } else {
                    "appearance-dark"
                }),
                if p.dark { I::Sun } else { I::Moon },
                move || s.set_theme(next),
            ))
            .child(
                icon_button(p, t!("open-settings"), I::Settings, move || {
                    s.settings.set(true)
                })
                .element_ref(&s.settings_opener)
                .focusable(true),
            ),
    )
}

// Keep both destinations mounted so changing pages retains keyboard focus.
fn navigation(ws: Workspace, p: Palette, mobile: bool) -> View {
    let mut strip = row()
        .flex_shrink_0()
        .label(t!("primary-navigation"))
        .gap(px(if mobile { 8. } else { 4. }));
    for (page, key, hint, filled, outline) in [
        (
            WorkspacePage::Browse,
            "nav-archive",
            "nav-archive-hint",
            I::Archive,
            I::ArchiveLine,
        ),
        (
            WorkspacePage::Editor,
            "nav-editor",
            "nav-editor-hint",
            I::Pencil,
            I::PencilLine,
        ),
    ] {
        let active = move || ws.page.get() == page;
        let glyph = dynamic(move || {
            if active() {
                icon(filled, 23., p.on_tonal)
            } else {
                icon(outline, 23., p.body)
            }
        });
        let caption = label(t!(key), if mobile { 13. } else { 15. }, 600, p.body)
            .text_color(move || rgb(if active() { p.on_tonal } else { p.body }));
        let tab = expressive(button(t!(key), move || ws.page.set(page)))
            .hint(t!(hint))
            .accessibility_state(move || AccessibilityState {
                selected: active(),
                ..Default::default()
            })
            .rounded(px(25.));
        strip = strip.child(if mobile {
            tab.flex_col()
                .flex_1()
                .gap(px(4.))
                .h(px(64.))
                .child(
                    expressive(row().h(px(33.)).rounded(px(17.)).justify_center())
                        .w(move || px(if active() { 68. } else { 44. }))
                        .bg(move || rgb(if active() { p.tonal } else { p.page }))
                        .child(glyph),
                )
                .child(caption)
        } else {
            tab.min_w(px(132.))
                .h(px(48.))
                .px(px(20.))
                .gap(px(9.))
                .bg(move || rgb(if active() { p.tonal } else { p.page }))
                .hover(move |s| s.bg(rgb(p.control)))
                .active(|s| s.rounded(px(13.)).scale(0.97))
                .child(glyph)
                .child(caption)
        });
    }
    strip
}

fn home(ws: Workspace, p: Palette, w: f32, h: f32) -> View {
    let compact = w < 596.;
    let short = h < 550.;
    let heading = (w * 0.056).clamp(if w < 340. { 26. } else { 32. }, 46.);
    let art_width = (h * if short { 0.35 } else { 0.54 })
        .clamp(120., 412.)
        .min((w - 36.).max(0.));
    let open = action(
        p,
        Tone::Filled,
        t!("choose-dz-files"),
        I::FolderOpen,
        move || ws.open(),
    );
    let create = action(
        p,
        Tone::Tonal,
        t!("create-new-archive"),
        I::Plus,
        move || ws.new_archive(),
    );
    let mut actions = view()
        .gap(px(if short { 8. } else { 12. }))
        .mt(px(if short { 16. } else { 28. }))
        .items_center();
    if compact {
        actions = actions.w_full().max_w(px(340.));
    } else {
        actions = actions.flex_row();
    }
    for item in [open, create] {
        let item = item
            .min_h(px(if short { 48. } else { 56. }))
            .px(px(26.))
            .rounded(px(28.));
        actions = actions.child(if compact { item.w_full() } else { item });
    }
    card(p, if compact { 28. } else { 36. })
        .min_h(px(h))
        .px(px(if compact { 18. } else { 32. }))
        .py(px(if short {
            12.
        } else if compact {
            22.
        } else {
            32.
        }))
        .items_center()
        .justify_center()
        .child(archive_art(p, art_width))
        .child(
            label(t!("empty-open-title"), heading, 640, p.ink)
                .text_center()
                .mt(px(if short { 8. } else { 18. }))
                .letter_spacing(px(-heading * 0.018)),
        )
        .child(
            label(
                t!("empty-open-description"),
                if compact { 15. } else { 16. },
                400,
                p.muted,
            )
            .text_center()
            .mt(px(12.))
            .max_w(px(480.))
            .line_height(px(if short { 21. } else { 24. })),
        )
        .child(actions)
}

fn drop_target(ws: Workspace, p: Palette) -> View {
    let browsing = ws.page.get() == WorkspacePage::Browse;
    view()
        .absolute()
        .inset_0()
        .bg(rgba((p.page << 8) | 225))
        .items_center()
        .justify_center()
        .p(px(24.))
        .child(
            view()
                .w_full()
                .flex_1()
                .border(px(3.))
                .border_color(rgb(p.accent))
                .rounded(px(36.))
                .items_center()
                .justify_center()
                .p(px(20.))
                .gap(px(12.))
                .child(emblem(I::Drop, 88., p.on_accent, p.accent))
                .child(
                    label(
                        t!(if browsing {
                            "drop-open-title"
                        } else {
                            "drop-active-title"
                        }),
                        28.,
                        660,
                        p.ink,
                    )
                    .text_center(),
                )
                .child(
                    label(
                        t!(if browsing {
                            "drop-open-hint"
                        } else {
                            "drop-active-hint"
                        }),
                        16.,
                        400,
                        p.body,
                    )
                    .text_center(),
                ),
        )
}

fn progress(p: Palette, message: String) -> View {
    let glyph = crate::icons::artwork(include_str!("icons/brand.svg"), 54., 54.);
    let spinner = if reduce_motion() {
        glyph
    } else {
        glyph.animate_spin()
    };
    view()
        .absolute()
        .inset_0()
        .bg(rgba(0x100b215c))
        .items_center()
        .justify_center()
        .p(px(20.))
        .child(
            card(p, 30.)
                .max_w(px(420.))
                .p(px(32.))
                .items_center()
                .gap(px(10.))
                .role(AccessibilityRole::Progressbar)
                .label(message.clone())
                .child(spinner)
                .child(label(message, 20., 600, p.ink).text_center())
                .child(label(t!("busy-large-files"), 14., 400, p.muted).text_center()),
        )
}

fn snackbar(ws: Workspace, p: Palette, w: f32, ok: bool, msg: String) -> impl IntoElement {
    let dismiss = move || ws.toast.set(None);
    // NSH cancels the timer with the notification's owner when replaced.
    // Errors stay visible until explicitly acknowledged.
    if ok {
        drop(set_timeout(std::time::Duration::from_secs(5), dismiss));
    }
    nsh_base::toast()
        .transition_status(nsh_base::ToastTransitionStatus::Present)
        .accessibility_label(msg.clone())
        .on_dismiss_request(dismiss)
        .absolute()
        .bottom(px(if w < PHONE { MOBILE_NAV + 12. } else { 24. }))
        .self_center()
        .max_w(px((w - 32.).min(480.)))
        .child(
            button(t!("dismiss-notification"), dismiss)
                .min_h(px(54.))
                .px(px(16.))
                .py(px(12.))
                .rounded(px(18.))
                .bg(rgb(p.ink))
                .gap(px(12.))
                .child(icon(
                    if ok { I::CheckCircle } else { I::AlertCircle },
                    22.,
                    if ok {
                        if p.dark { 0x006451 } else { 0x91ead0 }
                    } else if p.dark {
                        0xb3261e
                    } else {
                        0xffb4ab
                    },
                ))
                .child(label(msg, 14., 500, p.page))
                .child(icon(I::X, 20., p.page)),
        )
}
