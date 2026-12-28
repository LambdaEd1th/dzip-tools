use super::*;

pub(super) fn settings(ws: Workspace, p: Palette, w: f32) -> View {
    let advanced = signal(false);
    let has_dz = computed(move || {
        ws.draft_files.with(|fs| {
            fs.iter().any(|f| f.compression == CompressionChoice::Dz)
                || fs.is_empty() && ws.compression.get() == CompressionChoice::Dz
        })
    });
    let pad = if w < 340. { 14. } else { 20. };
    let heading = row()
        .gap(px(10.))
        .mb(px(18.))
        .child(icon(I::Sliders, 23., p.accent_text))
        .child(label(t!("archive-settings"), 20., 620, p.ink).letter_spacing(px(-0.4)));
    let mut grid = nsh_base::radio_group()
        .accessibility_label(t!("default-algorithm"))
        .flex_col()
        .gap(px(4.));
    let columns = if w > 540. { 3 } else { 2 };
    for chunk in CompressionChoice::ALL.chunks(columns) {
        let mut line = row().gap(px(4.)).items_stretch();
        for (i, &method) in chunk.iter().enumerate() {
            let key = method_key(method);
            let active = move || ws.compression.get() == method;
            let radio = expressive(nsh_base::radio())
                .accessibility_label(t!(key))
                .checked(active)
                .on_change(move |_: &bool| ws.compression.set(method))
                .flex_row()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .min_w(px(0.))
                .flex_1()
                .min_h(px(44.))
                .py(px(6.))
                .px(px(8.))
                .gap(px(5.))
                .rounded_l(move || px(if i == 0 || active() { 24. } else { 7. }))
                .rounded_r(move || {
                    px(if i + 1 == columns || active() {
                        24.
                    } else {
                        7.
                    })
                })
                .bg(move || rgb(if active() { p.accent } else { p.control }))
                .focus_visible(move |s| {
                    s.outline(px(2.))
                        .outline_color(rgb(p.accent))
                        .outline_offset(px(2.))
                })
                .active(|s| s.rounded(px(12.)).scale(0.97))
                .child(when(active, move || icon(I::Check, 17., p.on_accent)))
                .child(
                    label(t!(key), 14., 600, p.body)
                        .text_center()
                        .text_color(move || rgb(if active() { p.on_accent } else { p.body })),
                );
            line = line.child(radio);
        }
        grid = grid.child(line);
    }
    card(p, if w < 340. { 22. } else { 28. })
        .p(px(pad))
        .child(heading)
        .child(caption(t!("archive-name"), p))
        .child(
            field(p)
                .min_h(px(50.))
                .px(px(14.))
                .gap(px(10.))
                .child(icon(I::ArchiveLine, 20., p.muted))
                .child(
                    input()
                        .label(t!("archive-name"))
                        .value(move || ws.archive_name.get())
                        .on_change(move |v: &str| ws.archive_name.set(v.to_owned()))
                        .text_size(px(15.))
                        .text_color(rgb(p.ink))
                        .flex_1()
                        .min_w(px(0.)),
                ),
        )
        .child(
            row()
                .mt(px(16.))
                .mb(px(8.))
                .gap(px(6.))
                .child(label(t!("default-algorithm"), 14., 600, p.body).flex_1())
                .child(when(
                    move || !ws.draft_files.with(Vec::is_empty),
                    move || {
                        button(t!("apply-all"), move || {
                            let method = ws.compression.get_untracked();
                            ws.draft_files.update(|fs| {
                                for f in fs {
                                    f.replace_compression(method)
                                }
                            });
                        })
                        .min_h(px(38.))
                        .px(px(10.))
                        .max_w(px(138.))
                        .rounded(px(19.))
                        .bg(rgb(p.tonal))
                        .child(label(t!("apply-all"), 13., 600, p.on_tonal).text_center())
                    },
                )),
        )
        .child(grid)
        .child(dynamic(move || {
            let key = method_key(ws.compression.get());
            label(t!(&format!("{key}-description")), 13., 450, p.muted)
                .mt(px(8.))
                .mx(px(4.))
                .min_h(px(20.))
        }))
        .child(view().h(px(1.)).my(px(16.)).bg(rgb(p.line)))
        .child(caption(t!("data-alignment"), p))
        .child(dynamic(move || {
            let value = ws.alignment.get();
            let alignment = |v| {
                t!(match v {
                    512 => "alignment-512",
                    2048 => "alignment-2048",
                    4096 => "alignment-4096",
                    _ => "alignment-none",
                })
            };
            choice(
                t!("choose-alignment"),
                alignment(value),
                value.to_string(),
                [0, 512, 2048, 4096]
                    .map(|v| SelectItem::new(v.to_string(), alignment(v)))
                    .to_vec(),
                p,
                false,
                move |v| {
                    if let Ok(v) = v.parse() {
                        ws.alignment.set(v)
                    }
                },
            )
        }))
        .child(toggle(
            p,
            "random-access",
            "random-access-description",
            move || ws.random_access.get(),
            || false,
            move |on| {
                ws.random_access.set(on);
                ws.draft_files.update(|fs| {
                    for f in fs {
                        f.preserved_segments = None
                    }
                });
            },
        ))
        .child(toggle(
            p,
            "common-buffer",
            "common-buffer-description",
            move || ws.dz_options.get().use_combuf,
            move || !has_dz.get(),
            move |on| {
                ws.dz_options.update(|dz| {
                    dz.use_combuf = on;
                    if on {
                        dz.combuf_static_tables = true;
                        dz.ref_length_table_size = dz.ref_length_table_size.max(1);
                        dz.ref_length_tables = dz.ref_length_tables.max(1);
                        dz.ref_offset_table_size = dz.ref_offset_table_size.max(1);
                        dz.ref_offset_tables = dz.ref_offset_tables.max(1);
                        dz.big_min_match = dz.big_min_match.max(1);
                    }
                })
            },
        ))
        .child(
            button(t!("dz-advanced"), move || advanced.update(|v| *v = !*v))
                .mt(px(12.))
                .p(px(14.))
                .gap(px(10.))
                .rounded(px(18.))
                .bg(rgb(p.soft_bg))
                .hover(move |s| s.bg(rgb(p.control)))
                .disabled(move || !has_dz.get())
                .opacity(move || if has_dz.get() { 1.0_f32 } else { 0.45 })
                .accessibility_state(move || AccessibilityState {
                    has_popup: true,
                    expanded: Some(advanced.get() && has_dz.get()),
                    ..Default::default()
                })
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(4.))
                        .child(label(t!("dz-advanced"), 14., 600, p.ink))
                        .child(label(t!("dz-advanced-description"), 13., 400, p.muted)),
                )
                .child(icon(I::ChevronRight, 22., p.body)),
        )
        .child(when(
            move || has_dz.get() && advanced.get(),
            move || parameter_dialog(ws, p, advanced),
        ))
        .child(
            row()
                .gap(px(10.))
                .mt(px(16.))
                .p(px(14.))
                .rounded(px(18.))
                .bg(rgb(p.mint))
                .child(icon(I::ShieldCheck, 22., p.on_mint))
                .child(
                    view()
                        .flex_1()
                        .gap(px(3.))
                        .child(label(t!("local-processing"), 14., 600, p.on_mint))
                        .child(label(
                            t!(if cfg!(target_arch = "wasm32") {
                                "local-processing-web"
                            } else {
                                "local-processing-desktop"
                            }),
                            13.,
                            400,
                            p.on_mint,
                        )),
                ),
        )
}

fn caption(s: String, p: Palette) -> Text {
    label(s, 14., 600, p.body).mb(px(8.))
}
fn toggle(
    p: Palette,
    key: &str,
    hint: &str,
    on: impl Fn() -> bool + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    set: impl Fn(bool) + 'static,
) -> impl IntoElement {
    let title = t!(key);
    let description = t!(hint);
    nsh_base::switch()
        .checked(on)
        .disabled(disabled)
        .accessibility_label(title.clone())
        .accessibility_hint(description.clone())
        .on_change(move |checked: &bool| set(*checked))
        .app_class(format!(
            "flex-row-reverse items-center gap-[12px] py-[14px] border-b border-[#{:06x}] cursor-pointer active:opacity-80 disabled:opacity-45",
            p.line
        ))
        .track_class(format!(
            "flex-row shrink-0 items-center w-[52px] h-[32px] rounded-[16px] border-2 border-[#{:06x}] bg-[#{:06x}] checked:bg-[#{:06x}] checked:border-[#{:06x}]",
            p.soft, p.control, p.accent, p.accent
        ))
        .thumb_class(format!(
            "w-[16px] h-[16px] ml-[6px] rounded-full bg-[#{:06x}] checked:bg-[#{:06x}] checked:ml-[22px] checked:w-[24px] checked:h-[24px] {}",
            p.muted, p.on_accent, if reduce_motion() { "" } else { "transition-all duration-150" }
        ))
        .child(view().flex_1().min_w(px(0.)).gap(px(3.))
            .child(label(title, 15., 600, p.ink))
            .child(label(description, 13., 400, p.muted)))
}

fn parameter_dialog(ws: Workspace, p: Palette, advanced: Signal<bool>) -> Dialog {
    let viewport = window();
    let small = viewport.width.0 < 608.;
    let close = move || advanced.set(false);
    let panel = crate::ui::dialog_panel(
        p,
        (viewport.width.0 - 24.).clamp(1., 760.),
        (viewport.height.0 - 32.).clamp(1., 790.),
    )
    .child(crate::ui::dialog_header(
        p,
        I::Sliders,
        t!("dz-advanced"),
        t!("dz-advanced-description"),
        t!("close-parameters"),
        close,
    ))
    .child(
        scroll()
            .flex_1()
            .min_h(px(0.))
            .child(parameters(ws, p, small)),
    );
    crate::ui::dialog_frame(t!("dz-advanced"), panel, close)
}

fn parameters(ws: Workspace, p: Palette, small: bool) -> View {
    let dz = ws.dz_options;
    let common = move || dz.get().use_combuf;
    let min_ref = move || i64::from(common());
    // Numeric inputs keep editing and stepping semantics from the native
    // NumberInput, including blur/Enter clamping and keyboard accessibility.
    macro_rules! param {
        ($name:literal,$field:ident,$hint:expr,$min:expr,$max:expr,$disabled:expr) => {
            parameter(
                p,
                $name,
                $hint,
                move || i64::from(dz.get().$field),
                $min,
                $max,
                $disabled,
                move |val| dz.update(|opts| opts.$field = val as _),
            )
        };
    }
    view()
        .flex_col()
        .px(px(if small { 16. } else { 24. }))
        .pb(px(24.))
        .gap(px(12.))
        .child(
            row()
                .justify_between()
                .gap(px(6.))
                .child(label(t!("encoding-references"), 14., 650, p.ink).flex_1())
                .child(
                    button(t!("reset-defaults"), move || {
                        dz.set(DzCompressionOptions::default())
                    })
                    .max_w(px(134.))
                    .min_h(px(40.))
                    .rounded_full()
                    .px(px(8.))
                    .bg(rgb(p.tonal))
                    .child(
                        label(t!("reset-defaults"), 13., 600, p.on_tonal)
                            .flex_shrink_1()
                            .text_center(),
                    ),
                ),
        )
        .child(toggle(
            p,
            "preprocess-analysis",
            "preprocess-description",
            move || dz.get().preprocess,
            move || !common(),
            move |v| dz.update(|o| o.preprocess = v),
        ))
        .child(toggle(
            p,
            "combuf-static-tables",
            "combuf-static-description",
            move || dz.get().combuf_static_tables,
            common,
            move |v| dz.update(|o| o.combuf_static_tables = v),
        ))
        .child(parameter_grid(
            small,
            vec![
                param!(
                    "max_mem_usage",
                    max_mem_usage,
                    t!("minus-one-unlimited"),
                    || -1,
                    i32::MAX as i64,
                    || false
                ),
                param!(
                    "trim_reference_factor",
                    trim_reference_factor,
                    t!("common-buffer-only"),
                    || i32::MIN as i64,
                    i32::MAX as i64,
                    move || !common()
                ),
                param!(
                    "max_common_match",
                    max_common_match,
                    t!("zero-unlimited"),
                    || 0,
                    u32::MAX as i64,
                    move || !common()
                ),
            ],
        ))
        .child(label(t!("range-model"), 14., 650, p.ink).mt(px(6.)))
        .child(parameter_grid(
            small,
            vec![
                param!(
                    "WinSize",
                    win_size,
                    t!("stored-archive-settings"),
                    || 0,
                    30,
                    || false
                ),
                param!(
                    "OffsetTableSize",
                    offset_table_size,
                    "1–15".into(),
                    || 1,
                    15,
                    || false
                ),
                param!(
                    "OffsetTables",
                    offset_tables,
                    "1–255".into(),
                    || 1,
                    255,
                    || false
                ),
                param!(
                    "OffsetContexts",
                    offset_contexts,
                    "1–8".into(),
                    || 1,
                    8,
                    || false
                ),
                param!(
                    "RefLengthTableSize",
                    ref_length_table_size,
                    "0–15".into(),
                    min_ref,
                    15,
                    || false
                ),
                param!(
                    "RefLengthTables",
                    ref_length_tables,
                    "0–255".into(),
                    min_ref,
                    255,
                    || false
                ),
                param!(
                    "RefOffsetTableSize",
                    ref_offset_table_size,
                    "0–15".into(),
                    min_ref,
                    15,
                    || false
                ),
                param!(
                    "RefOffsetTables",
                    ref_offset_tables,
                    "0–255".into(),
                    min_ref,
                    255,
                    || false
                ),
                param!(
                    "BigMinMatch",
                    big_min_match,
                    "0–255".into(),
                    min_ref,
                    255,
                    || false
                ),
            ],
        ))
}
fn parameter_grid(small: bool, fields: Vec<View>) -> View {
    if small {
        return view().gap(px(8.)).children(fields);
    }
    let mut fields = fields.into_iter();
    let mut grid = view().flex_col().gap(px(8.));
    while let Some(first) = fields.next() {
        grid = grid.child(
            row()
                .gap(px(8.))
                .items_stretch()
                .child(first.flex_1())
                .child(fields.next().unwrap_or_else(view).flex_1()),
        );
    }
    grid
}
#[allow(clippy::too_many_arguments)]
fn parameter(
    p: Palette,
    name: &'static str,
    hint: String,
    value: impl Fn() -> i64 + 'static,
    min: impl Fn() -> i64 + Copy + 'static,
    max: i64,
    disabled: impl Fn() -> bool + Copy + 'static,
    change: impl Fn(i64) + 'static,
) -> View {
    let step = format!(
        "w-[44px] h-[44px] shrink-0 items-center justify-center rounded-full bg-[#{:06x}] cursor-pointer active:opacity-80 disabled:opacity-45",
        p.tonal
    );
    card(p, 18.)
        .gap(px(8.))
        .p(px(14.))
        .opacity(move || if disabled() { 0.45_f32 } else { 1. })
        .child(label(name, 14., 600, p.ink))
        .child(
            field(p).rounded_full().child(
                nsh_base::number_input()
                    .flex_row()
                    .flex_1()
                    .min_w(px(0.))
                    .items_center()
                    .accessibility_label(name)
                    .value(move || Some(value() as f64))
                    .min(move || Some(min() as f64))
                    .max(max as f64)
                    .disabled(disabled)
                    .increment_button_class(step.clone())
                    .decrement_button_class(step)
                    .input_class(format!(
                        "min-w-0 flex-1 h-[44px] text-center text-[15px] text-[#{:06x}]",
                        p.ink
                    ))
                    .increment_button(icon(I::Plus, 20., p.on_tonal))
                    .decrement_button(icon(I::Minus, 20., p.on_tonal))
                    .on_change(move |v: &Option<f64>| {
                        if let Some(v) = v {
                            let n = *v as i64;
                            if (min()..=max).contains(&n) {
                                change(n);
                            }
                        }
                    }),
            ),
        )
        .child(label(hint, 13., 400, p.muted))
}
