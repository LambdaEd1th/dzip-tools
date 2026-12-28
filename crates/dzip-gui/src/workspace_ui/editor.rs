//! Create/edit workspace. Inputs and keyed file rows stay mounted as their
//! values change, so typing a name does not replace the focused text field.

use crate::{
    browser,
    icons::{IconName as I, icon_for_file},
    model::{CompressionChoice, DraftFile, DzCompressionOptions, human_size},
    runtime::Workspace,
    widgets::*,
};
use nsh_base::{SelectItem, SelectValue};
use nsh_core::element::input;
use nsh_core::prelude::*;

mod settings;

pub(crate) fn editor(ws: Workspace, p: Palette, w: f32, h: f32) -> View {
    let editing = ws.editor_mode.get().source_name().map(str::to_owned);
    let narrow = w < 770.;
    let mut actions = row().gap(px(8.));
    if editing.is_some() {
        let new = action(
            p,
            Tone::Tonal,
            t!("create-new-archive"),
            I::Plus,
            move || ws.new_archive(),
        );
        actions = actions.child(if narrow { new.flex_1().px(px(8.)) } else { new });
    }
    let empty = move || ws.draft_files.with(Vec::is_empty);
    let save = action(
        p,
        Tone::Filled,
        t!(if editing.is_some() {
            "save-archive"
        } else {
            "create-and-save"
        }),
        I::PackageCheck,
        move || ws.save(),
    )
    .disabled(empty)
    .opacity(move || if empty() { 0.45_f32 } else { 1. });
    actions = actions.child(if narrow {
        save.flex_1().px(px(8.))
    } else {
        save
    });
    let title = editing
        .as_ref()
        .map_or_else(|| t!("create-title"), |n| t!("edit-title", name = n));
    let hint = t!(if editing.is_some() {
        "edit-notice"
    } else {
        "create-description"
    });
    let intro = row()
        .gap(px(14.))
        .child(
            emblem(
                I::EditDoc,
                if narrow { 48. } else { 60. },
                p.on_mint,
                p.mint,
            )
            .rounded(px(if narrow { 17. } else { 21. })),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .gap(px(2.))
                .child(
                    label(title, if narrow { 24. } else { 32. }, 650, p.ink)
                        .letter_spacing(px(-0.6))
                        .truncate(),
                )
                .child(label(hint, if narrow { 13. } else { 14. }, 450, p.muted)),
        );
    let header = if narrow {
        view().child(intro)
    } else {
        row().child(intro.flex_1())
    }
    .gap(px(14.))
    .px(px(if narrow { 2. } else { 8. }))
    .py(px(6.))
    .flex_shrink_0()
    .child(actions);
    let page = view().min_w(px(0.)).gap(px(14.)).child(header);
    if w >= 960. {
        let width = (w * 0.31).clamp(336., 406.);
        page.h(px(h.max(490.))).child(
            view()
                .flex_row()
                .flex_1()
                .min_h(px(0.))
                .gap(px(16.))
                .child(
                    draft_panel(ws, p, w - width - 16., true)
                        .flex_1()
                        .min_h(px(0.)),
                )
                .child(
                    card(p, 28.)
                        .w(px(width))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.))
                                .child(settings::settings(ws, p, width)),
                        ),
                ),
        )
    } else {
        page.child(draft_panel(ws, p, w, false))
            .child(settings::settings(ws, p, w))
            .pb(px(12.))
    }
}

fn field(p: Palette) -> View {
    row()
        .rounded(px(14.))
        .bg(rgb(p.soft_bg))
        .hover(move |s| s.bg(rgb(p.control)))
        .focus_within(move |s| s.outline(px(2.)).outline_color(rgb(p.accent)))
}

fn pair(a: String, b: String, p: Palette) -> View {
    view()
        .flex_1()
        .min_w(px(0.))
        .gap(px(3.))
        .child(label(a, 15., 600, p.ink).truncate())
        .child(label(b, 13., 400, p.muted))
}

fn remove(p: Palette, title: String, go: impl Fn() + 'static) -> View {
    button(title, go)
        .w(px(44.))
        .h(px(44.))
        .rounded(px(22.))
        .flex_shrink_0()
        .hover(move |s| s.bg(rgba((p.danger << 8) | 20)))
        .child(icon(I::Trash, 21., p.danger))
}

fn draft_panel(ws: Workspace, p: Palette, w: f32, split: bool) -> View {
    let compact = w < 670.;
    let empty = move || ws.draft_files.with(Vec::is_empty);
    let heading = view()
        .min_w(px(0.))
        .child(label(t!("draft-files"), 20., 620, p.ink).letter_spacing(px(-0.35)))
        .child(dynamic(move || {
            ws.draft_files.with(|files| {
                label(
                    t!(
                        "draft-summary",
                        count = files.len(),
                        size = human_size(files.iter().map(|f| f.bytes.len() as u64).sum())
                    ),
                    13.,
                    450,
                    p.muted,
                )
            })
        }));
    let files = action(p, Tone::Tonal, t!("add-files"), I::Plus, move || {
        ws.add_files()
    });
    let folder = action(p, Tone::Quiet, t!("add-folder"), I::FolderPlus, move || {
        ws.add_folder()
    });
    let mut intro = row().child(heading.flex_1()).child(when(
        move || !empty(),
        move || remove(p, t!("clear"), move || ws.clear_draft()),
    ));
    let mut actions = row().gap(px(8.));
    if compact {
        actions = actions
            .child(files.flex_1().px(px(8.)))
            .child(folder.flex_1().px(px(8.)));
    } else {
        intro = intro.flex_1();
        actions = actions.child(files).child(folder);
    }
    let pad = if compact { 14. } else { 20. };
    let head = if compact { view() } else { row() };
    card(p, if compact { 22. } else { 28. })
        .overflow_hidden()
        .child(
            head.p(px(pad))
                .gap(px(12.))
                .flex_shrink_0()
                .child(intro)
                .child(actions),
        )
        .child(when(empty, move || {
            let width = if compact { 180. } else { 260. };
            let drop = button(t!("drop-files"), move || ws.add_files())
                .flex_col()
                .mx(px(pad))
                .mb(px(pad))
                .p(px(16.))
                .rounded(px(24.))
                .bg(rgb(p.soft_bg))
                .hover(move |s| s.bg(rgb(p.tonal)))
                .child(crate::icons::artwork(
                    include_str!("../icons/draft.svg"),
                    width,
                    width * 170. / 288.,
                ))
                .child(
                    label(
                        t!("drop-files"),
                        if compact { 19. } else { 23. },
                        620,
                        p.ink,
                    )
                    .mt(px(16.))
                    .text_center(),
                )
                .child(
                    label(t!("drop-files-hint"), 14., 450, p.muted)
                        .mt(px(6.))
                        .text_center(),
                );
            if split {
                drop.flex_1().min_h(px(260.))
            } else {
                drop.min_h(px(244.))
            }
        }))
        .child(when(
            move || !empty(),
            move || {
                let table = draft_table(ws, p, compact);
                if split {
                    view()
                        .flex_1()
                        .min_h(px(0.))
                        .child(scroll().flex_1().min_h(px(0.)).child(table))
                } else {
                    view()
                        .max_h(px(460.))
                        .child(scroll().min_h(px(0.)).child(table))
                }
            },
        ))
}

fn draft_table(ws: Workspace, p: Palette, compact: bool) -> View {
    let listing = computed(move || {
        ws.draft_files
            .with(|files| browser::build_draft_browser_listing(files, &ws.draft_path.get()))
    });
    let crumbs = dynamic(move || {
        let path = ws.draft_path.get();
        let parent = browser::parent_browser_directory(&path);
        let mut trail = row().gap(px(4.)).px(px(16.)).pb(px(8.));
        if !path.is_empty() {
            trail = trail.child(icon_button(p, t!("go-parent-folder"), I::Back, move || {
                ws.draft_path.set(parent.clone())
            }));
        }
        trail = trail.child(
            button(t!("root"), move || ws.draft_path.set(String::new()))
                .h(px(40.))
                .px(px(8.))
                .gap(px(6.))
                .rounded_full()
                .hover(move |s| s.bg(rgb(p.soft_bg)))
                .child(icon(I::Home, 18., p.accent_text))
                .child(label(t!("root"), 14., 600, p.accent_text)),
        );
        for c in browser::browser_breadcrumbs(&path) {
            trail = trail.child(icon(I::ChevronRight, 18., p.muted)).child(
                button(c.name.clone(), move || ws.draft_path.set(c.path.clone()))
                    .px(px(8.))
                    .h(px(40.))
                    .rounded_full()
                    .hover(move |s| s.bg(rgb(p.soft_bg)))
                    .child(label(c.name, 14., 550, p.body)),
            );
        }
        scroll()
            .horizontal()
            .scrollbar(false)
            .h(px(52.))
            .label(t!("archive-path"))
            .child(trail)
    });
    let mut cols = row()
        .px(px(16.))
        .min_h(px(44.))
        .bg(rgb(p.soft_bg))
        .child(label(t!("name"), 13., 600, p.muted).flex_1());
    if !compact {
        for (k, width) in [("algorithm", 134.), ("volume", 150.)] {
            cols = cols.child(label(t!(k), 13., 600, p.muted).w(px(width)));
        }
        cols = cols.child(view().w(px(44.)));
    }
    view()
        .child(crumbs)
        .child(cols)
        .child(each(
            move || listing.with(|l| l.0.clone()),
            |f| f.path.clone(),
            move |f, _| dynamic(move || folder_row(ws, p, f.get())),
        ))
        .child(each(
            move || listing.with(|l| l.1.clone()),
            |f| f.id,
            move |f, _| file_row(ws, p, f, compact),
        ))
        .child(when(
            move || listing.with(|l| l.0.is_empty() && l.1.is_empty()),
            move || {
                row()
                    .p(px(18.))
                    .child(pair(t!("empty-folder"), t!("empty-folder-hint"), p))
            },
        ))
        .child(dynamic(move || {
            listing.with(|l| {
                label(
                    t!("directory-summary", folders = l.0.len(), files = l.1.len()),
                    13.,
                    400,
                    p.muted,
                )
                .p(px(16.))
            })
        }))
}

fn folder_row(ws: Workspace, p: Palette, f: browser::FolderView) -> View {
    let path = f.path.clone();
    let open = t!("open-folder", name = f.name);
    let label = t!("remove-folder-label", path = f.path);
    let count = t!(
        "draft-summary",
        count = f.file_count,
        size = human_size(f.size)
    );
    row()
        .px(px(16.))
        .gap(px(10.))
        .border_b_1()
        .border_color(rgb(p.line))
        .child(
            button(open, move || ws.draft_path.set(path.clone()))
                .flex_1()
                .min_h(px(72.))
                .justify_start()
                .gap(px(12.))
                .child(file_emblem(p, I::Folder, 40.))
                .child(pair(f.name, count, p))
                .child(icon(I::ChevronRight, 20., p.muted)),
        )
        .child(remove(p, label, move || {
            ws.draft_files
                .update(|files| browser::remove_draft_folder(files, &f.path))
        }))
}

fn update_file(ws: Workspace, id: u64, f: impl FnOnce(&mut DraftFile)) {
    ws.draft_files.update(|files| {
        if let Some(file) = files.iter_mut().find(|file| file.id == id) {
            f(file)
        }
    });
}
fn file_row(ws: Workspace, p: Palette, file: ReadSignal<DraftFile>, compact: bool) -> View {
    let f = file.get_untracked();
    let id = f.id;
    let name = signal(browser::draft_file_name(&f.path).to_owned());
    // A name can be temporarily empty when the user selects all and retypes.
    // Commit on leaving the field, so the sorted listing doesn't move or
    // remove the focused row underneath their cursor.
    let commit = move || {
        let next = name.get_untracked();
        if next.trim().is_empty() {
            name.set(file.with_untracked(|f| browser::draft_file_name(&f.path).to_owned()));
        } else {
            update_file(ws, id, |f| {
                f.path = browser::replace_draft_file_name(&f.path, &next)
            });
        }
    };

    let title = row()
        .gap(px(10.))
        .flex_1()
        .child(dynamic(move || {
            file.with(|f| file_emblem(p, icon_for_file(&f.path), 40.))
        }))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .gap(px(3.))
                .child(
                    field(p)
                        .px(px(10.))
                        .gap(px(5.))
                        .child(
                            input()
                                .label(move || {
                                    file.with(|f| {
                                        SharedString::from(t!(
                                            "rename-archive-entry-label",
                                            path = f.path
                                        ))
                                    })
                                })
                                .value(move || name.get())
                                .text_size(px(14.))
                                .text_color(rgb(p.ink))
                                .h(px(40.))
                                .min_w(px(0.))
                                .flex_1()
                                .on_change(move |value: &str| name.set(value.to_owned()))
                                .on_blur(commit)
                                .on_submit(move |_: &str| commit()),
                        )
                        .child(icon(I::Pencil, 15., p.muted)),
                )
                .child(label(human_size(f.bytes.len() as u64), 13., 400, p.muted).ml(px(8.))),
        );
    let volume = move |v: u16| {
        if v == 0 {
            t!("main-volume")
        } else {
            t!("volume-value", number = v)
        }
    };
    let compression = dynamic(move || {
        let f = file.get();
        let current = method_key(f.compression);
        let caption = t!(current);
        let a = t!("set-compression-for", path = f.path, algorithm = caption);
        choice(
            a,
            caption,
            current.to_owned(),
            CompressionChoice::ALL
                .into_iter()
                .map(|m| SelectItem::new(method_key(m), t!(method_key(m))))
                .collect(),
            p,
            true,
            move |v| {
                if let Some(method) = CompressionChoice::ALL
                    .into_iter()
                    .find(|m| method_key(*m) == v)
                {
                    update_file(ws, id, |f| f.replace_compression(method));
                }
            },
        )
    });
    let volumes = dynamic(move || {
        let f = file.get();
        let caption = volume(f.volume);
        let a = t!("set-volume-for", path = f.path, volume = caption);
        let max = ws
            .draft_files
            .with(|all| all.iter().map(|f| f.volume).max().unwrap_or(0));
        let mut options: Vec<_> = (0..=max)
            .map(|v| SelectItem::new(v.to_string(), volume(v)))
            .collect();
        if let Some(v) = max.checked_add(1) {
            options.push(SelectItem::new(
                v.to_string(),
                t!("new-volume-option", number = v),
            ));
        }
        choice(
            a,
            caption,
            f.volume.to_string(),
            options,
            p,
            true,
            move |v| {
                if let Ok(vol) = v.parse() {
                    update_file(ws, id, |f| f.replace_volume(vol));
                }
            },
        )
    });

    let delete = dynamic(move || {
        remove(
            p,
            file.with(|f| t!("remove-file-label", path = f.path)),
            move || ws.draft_files.update(|files| files.retain(|f| f.id != id)),
        )
    });
    let line = if compact {
        view()
            .gap(px(8.))
            .child(row().gap(px(4.)).child(title).child(delete))
            .child(
                row()
                    .gap(px(8.))
                    .child(view().flex_1().min_w(px(0.)).child(compression))
                    .child(view().flex_1().min_w(px(0.)).child(volumes)),
            )
    } else {
        row()
            .gap(px(8.))
            .child(title)
            .child(view().w(px(126.)).child(compression))
            .child(view().w(px(142.)).child(volumes))
            .child(delete)
    };
    line.px(px(16.))
        .py(px(12.))
        .border_b_1()
        .border_color(rgb(p.line))
}
fn method_key(m: CompressionChoice) -> &'static str {
    match m {
        CompressionChoice::Dz => "compression-dz",
        CompressionChoice::Zlib => "compression-zlib",
        CompressionChoice::Bzip => "compression-bzip",
        CompressionChoice::Lzma => "compression-lzma",
        CompressionChoice::Copy => "compression-copy",
        CompressionChoice::Zero => "compression-zero",
    }
}
fn choice(
    a: String,
    title: String,
    value: String,
    items: Vec<SelectItem>,
    p: Palette,
    compact: bool,
    change: impl Fn(&str) + 'static,
) -> View {
    let expanded = signal(false);
    let trigger = field(p)
        .w_full()
        .min_h(px(if compact { 44. } else { 50. }))
        .px(px(12.))
        .py(px(6.))
        .gap(px(4.))
        .cursor(Cursor::Pointer)
        .child(label(title, 14., 550, p.body).flex_1())
        .child(
            icon(I::ChevronDown, 19., p.muted)
                .rotate(move || deg(if expanded.get() { 180. } else { 0. })),
        );
    let selected = value.clone();
    view().min_w(px(0.)).child(
        nsh_base::select()
            .accessibility_label(a)
            .value(SelectValue::from(value))
            .items(items)
            .cover(false)
            .offset(px(4.))
            .popup_style(move |s| s.rounded(px(14.)).bg(rgb(p.surface_solid)).shadow_lg())
            .list_style(|s| s.p(px(5.)).max_h(px(260.)))
            .item_class("rounded-[9px] focus:bg-[#8771ef24] selected:bg-[#8771ef26]")
            .item_style(|s| {
                s.min_h(px(42.))
                    .px(px(6.))
                    .justify_center()
                    .cursor(Cursor::Pointer)
            })
            .render_item(move |i: &nsh_base::SelectEntry| {
                let active = i.value.as_ref() == selected.as_str();
                row()
                    .gap(px(6.))
                    .child(
                        view()
                            .w(px(15.))
                            .flex_shrink_0()
                            .children(active.then(|| icon(I::Check, 16., p.accent_text))),
                    )
                    .child(
                        label(
                            i.title.clone(),
                            14.,
                            550,
                            if active { p.accent_text } else { p.muted },
                        )
                        .line_height(px(18.))
                        .flex_1(),
                    )
            })
            .trigger(trigger)
            .on_open_change(move |e: &nsh_base::SelectEvent| {
                if let nsh_base::SelectEvent::OpenChange(on, _) = e {
                    expanded.set(*on);
                }
            })
            .on_change(move |v: &Option<SharedString>| {
                if let Some(v) = v {
                    change(v);
                }
            }),
    )
}
