use super::*;

const AUTHOR_URL: &str = "https://space.bilibili.com/8217621";
const REPO_URL: &str = "https://github.com/LambdaEd1th/dzip-tools";

pub(crate) fn dialog_frame(
    title: String,
    panel: View,
    close: impl Fn() + Copy + 'static,
) -> Dialog {
    nsh_base::dialog()
        .label(title)
        .animation(ModalAnimation::None)
        .on_cancel(close)
        .child(
            view()
                .flex_1()
                .items_center()
                .justify_center()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(rgba(0x100a236e))
                        .focusable(false)
                        .accessibility_elements_hidden(true)
                        .on_press(close),
                )
                .child(panel),
        )
}

pub(crate) fn panel(p: Palette, width: f32, height: f32) -> View {
    view()
        .w(px(width))
        .h(px(height))
        .rounded(px(30.))
        .bg(rgb(p.surface_solid))
        .overflow_hidden()
        .shadow_lg()
}

pub(crate) fn header(
    p: Palette,
    symbol: I,
    title: String,
    subtitle: String,
    close_label: String,
    close: impl Fn() + 'static,
) -> View {
    row()
        .flex_shrink_0()
        .p(px(20.))
        .gap(px(12.))
        .child(emblem(symbol, 46., p.on_tonal, p.tonal))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .gap(px(3.))
                .child(label(title, 23., 650, p.ink).letter_spacing(px(-0.45)))
                .child(label(subtitle, 13., 400, p.muted)),
        )
        .child(icon_button(p, close_label, I::X, close).bg(rgb(p.surface)))
}

fn section(p: Palette, symbol: I, title: String) -> View {
    view().gap(px(10.)).child(
        row()
            .gap(px(8.))
            .pl(px(4.))
            .child(icon(symbol, 19., p.accent_text))
            .child(label(title, 14., 650, p.accent_text)),
    )
}

fn themes(s: Shell, p: Palette, small: bool) -> View {
    let mut segments = nsh_base::radio_group()
        .accessibility_label(t!("appearance-mode"))
        .flex_row()
        .gap(px(4.));
    for (theme, key, symbol) in [
        (Appearance::System, "appearance-system", I::Monitor),
        (Appearance::Light, "appearance-light", I::Sun),
        (Appearance::Dark, "appearance-dark", I::Moon),
    ] {
        let active = s.theme.get() == theme;
        let color = if active { p.on_accent } else { p.body };
        let title = t!(key);
        let mut b = expressive(nsh_base::radio())
            .accessibility_label(title.clone())
            .checked(move || s.theme.get() == theme)
            .on_change(move |_: &bool| s.set_theme(theme))
            .flex_row()
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .focus_visible(move |s| {
                s.outline(px(2.))
                    .outline_color(rgb(p.accent))
                    .outline_offset(px(2.))
            })
            .flex_1()
            .min_w(px(0.))
            .min_h(px(52.))
            .gap(px(7.))
            .rounded_l(px(if active || theme == Appearance::System {
                26.
            } else {
                8.
            }))
            .rounded_r(px(if active || theme == Appearance::Dark {
                26.
            } else {
                8.
            }))
            .active(|s| s.rounded(px(14.)).scale(0.97));
        if active {
            b = b.element_ref(&s.selected_theme_radio).bg(rgb(p.accent));
        } else {
            b = b.bg(rgb(p.control)).hover(move |s| s.bg(rgb(p.tonal)));
        }
        if small {
            b = b.flex_col().gap(px(4.)).py(px(8.));
        }
        segments = segments.child(
            b.child(icon(symbol, 20., color))
                .child(label(title, if small { 13. } else { 14. }, 600, color).text_center()),
        );
    }
    section(p, I::Palette, t!("appearance-mode")).child(segments)
}

fn languages(p: Palette) -> View {
    let title = t!("interface-language");
    let current = app_i18n::current_language();
    let chosen = stored(current.clone());
    let items = available_locales()
        .into_iter()
        .map(|tag| {
            let name = t!("language-self", locale = tag);
            nsh_base::SelectItem::new(tag, name)
        })
        .collect::<Vec<_>>();
    let expanded = signal(false);
    let trigger = row()
        .min_h(px(52.))
        .px(px(16.))
        .rounded(px(16.))
        .bg(rgb(p.surface))
        .hover(move |s| s.bg(rgb(p.control)))
        .w_full()
        .justify_between()
        .cursor(Cursor::Pointer)
        .child(label(t!("language-self"), 15., 550, p.body))
        .child(
            icon(I::ChevronDown, 22., p.body)
                .rotate(move || deg(if expanded.get() { 180. } else { 0. })),
        );
    section(p, I::Languages, title.clone()).child(
        nsh_base::select()
            .accessibility_label(title)
            .items(items)
            .value(nsh_base::SelectValue::from(current.clone()))
            .trigger(trigger)
            .cover(false)
            .offset(px(4.))
            .popup_style(move |style| {
                style
                    .rounded(px(13.))
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface_solid))
                    .shadow_lg()
            })
            .list_style(|style| style.p(px(5.)).max_h(px(245.)))
            .item_class("rounded-[9px] focus:bg-[#8771ef26] selected:bg-[#8771ef26]")
            .item_style(|style| {
                style
                    .min_h(px(44.))
                    .px(px(10.))
                    .justify_center()
                    .cursor(Cursor::Pointer)
            })
            .render_item(move |item: &nsh_base::SelectEntry| {
                let active = item.value.as_ref() == current.as_str();
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(label(
                        item.title.clone(),
                        14.,
                        550,
                        if active { p.accent_text } else { p.muted },
                    ))
                    .children(active.then(|| icon(I::Check, 18., p.accent_text)))
            })
            .on_open_change(move |event: &nsh_base::SelectEvent| {
                if let nsh_base::SelectEvent::OpenChange(open, reason) = event {
                    expanded.set(*open);
                    // Select reports a choice even if the value didn't change:
                    // picking the system language explicitly must pin it too.
                    if !open && *reason == nsh_base::OpenChangeReason::Select {
                        choose_language(&chosen.get());
                    }
                }
            })
            .on_change(move |value: &Option<SharedString>| {
                if let Some(tag) = value {
                    chosen.replace(tag.to_string());
                    if !expanded.get_untracked() {
                        choose_language(tag); // Closed-trigger typeahead.
                    }
                }
            }),
    )
}

fn choose_language(tag: &str) {
    let Some(locale) = nsh_core::platform::Locale::parse(tag) else {
        return;
    };
    if let Err(error) = preferences::save_locale(locale.as_str()) {
        crate::session_log::event!(log::Level::Error, "{error}");
    }
    let name = t!("language-self", locale = tag);
    set_locale(Some(locale));
    crate::session_log::event!(log::Level::Info, "Interface language: {name}");
}

fn about(p: Palette) -> View {
    let mut details = card(p, 18.).px(px(16.)).py(px(6.));
    for (key, value, link) in [
        ("version", env!("CARGO_PKG_VERSION"), None),
        ("license", env!("CARGO_PKG_LICENSE"), None),
        ("author", "LambdaEd1th", Some(AUTHOR_URL)),
    ] {
        let line = row()
            .min_h(px(37.))
            .justify_between()
            .child(label(t!(key), 14., 400, p.muted));
        details = details.child(if let Some(url) = link {
            line.child(
                nsh_base::link().href(url).accessibility_label(value).child(
                    row()
                        .gap(px(6.))
                        .child(label(value, 14., 600, p.accent_text))
                        .child(icon(I::ArrowOut, 16., p.accent_text)),
                ),
            )
        } else {
            line.child(label(value, 14., 550, p.ink))
        });
    }
    section(p, I::Info, t!("about")).child(details).child(
        nsh_base::link()
            .href(REPO_URL)
            .accessibility_label("GitHub")
            .child(
                row()
                    .justify_center()
                    .gap(px(6.))
                    .min_h(px(42.))
                    .rounded_full()
                    .hover(move |s| s.bg(rgb(p.tonal)))
                    .child(label("GitHub", 15., 600, p.accent_text))
                    .child(icon(I::ArrowOut, 18., p.accent_text)),
            ),
    )
}

pub(super) fn settings(s: Shell, p: Palette, w: f32, h: f32) -> Dialog {
    let small = w < 490.;
    let close = move || s.settings.set(false);
    let view_logs = t!("view-application-logs");
    let log_section = section(p, I::ScrollText, t!("logs")).child(
        button(view_logs.clone(), move || s.logs.set(true))
            .element_ref(&s.logs_opener)
            .focusable(true)
            .min_h(px(52.))
            .px(px(16.))
            .rounded(px(16.))
            .bg(rgb(p.surface))
            .hover(move |s| s.bg(rgb(p.control)))
            .justify_between()
            .gap(px(8.))
            .child(label(view_logs, 15., 550, p.body).flex_1())
            .child(icon(I::ChevronRight, 22., p.body)),
    );
    let content = view()
        .w_full()
        .px(px(if small { 16. } else { 24. }))
        .pt(px(4.))
        .pb(px(16.))
        .gap(px(20.))
        .child(themes(s, p, small))
        .child(languages(p))
        .child(log_section)
        .child(about(p));
    let dialog = panel(
        p,
        (w - 24.).clamp(1., 480.),
        (h - 32.).clamp(1., if small { 630. } else { 612. }),
    )
    .child(header(
        p,
        I::Settings,
        t!("settings"),
        t!("settings-subtitle"),
        t!("close-settings"),
        close,
    ))
    .child(scroll().flex_1().min_h(px(0.)).child(content));
    dialog_frame(t!("settings"), dialog, close)
}

pub(super) fn logs(s: Shell, p: Palette, w: f32, h: f32) -> Dialog {
    let close = move || s.logs.set(false);
    let pad = if w < 480. { 14. } else { 22. };
    let area = view().flex_1().min_h(px(0.)).px(px(pad)).child(
        nsh_base::input()
            .flex_1()
            .min_h(px(0.))
            .multiline(true)
            .readonly(true)
            .auto_correct(false)
            .value(move || s.ws.logs.text())
            .placeholder(t!("no-log-entries"))
            .placeholder_color(rgb(p.muted))
            .text_color(rgb(p.body))
            .font_family("ui-monospace, Menlo, Consolas, monospace")
            .text_size(px(13.))
            .line_height(px(21.))
            .p(px(16.))
            .rounded(px(16.))
            .bg(rgb(p.surface))
            .label(t!("log-content")),
    );
    let actions = row()
        .flex_shrink_0()
        .justify_end()
        .gap(px(10.))
        .p(px(pad))
        .child(
            action(p, Tone::Tonal, t!("clear"), I::Trash, move || {
                s.ws.logs.clear()
            })
            .px(px(14.)),
        )
        .child(
            action(p, Tone::Filled, t!("export-log"), I::Download, move || {
                s.ws.save_logs()
            })
            .px(px(14.)),
        );
    let dialog = panel(p, (w - 24.).clamp(1., 780.), (h - 32.).clamp(1., 564.))
        .child(header(
            p,
            I::ScrollText,
            t!("application-logs"),
            t!("logs-subtitle"),
            t!("close-logs"),
            close,
        ))
        .child(area)
        .child(actions);
    dialog_frame(t!("application-logs"), dialog, close)
}
