//! Archive overview, navigable directory listing and file inspector.

use std::collections::HashSet;

use crate::{
    browser::{self, FolderView},
    icons::{IconName as I, icon_for_file},
    model::{EntryView, LoadedArchive, human_size, ratio_percent},
    runtime::Workspace,
    widgets::*,
};
use nsh_core::Checked;
use nsh_core::prelude::*;

pub(crate) fn browser(ws: Workspace, p: Palette, w: f32, h: f32) -> View {
    let Some(a) = ws.archive.get() else {
        return view();
    };
    let split = w >= 1010.;
    let overview = signal(false);
    let side = (w * 0.26).clamp(286., 356.);
    let table_w = if split { w - side - 16. } else { w };
    let header = heading(ws, p, w, &a, overview);
    let index = a.clone();
    let content = card(p, if w < 620. { 22. } else { 28. })
        .flex_1()
        .min_h(px(0.))
        .overflow_hidden()
        .child(toolbar(ws, p, table_w))
        .child(dynamic(move || table(ws, p, table_w, &index)));
    let mut columns = view()
        .flex_row()
        .gap(px(16.))
        .flex_1()
        .min_h(px(0.))
        .child(content);
    if split {
        columns = columns.child(
            scroll()
                .w(px(side))
                .flex_shrink_0()
                .rounded(px(28.))
                .overflow_hidden()
                .child(dynamic(move || match focused(ws, &a) {
                    Some(entry) => inspector(ws, p, entry),
                    None => summary(p, &a),
                })),
        );
    } else {
        columns = columns.child(dynamic(move || {
            let entry = focused(ws, &a);
            (overview.get() || entry.is_some()).then(|| {
                let close = move || {
                    overview.set(false);
                    ws.focused_entry.set(None);
                };
                let title = t!(if entry.is_some() {
                    "file-details"
                } else {
                    "archive-overview"
                });
                let body = if let Some(entry) = entry {
                    inspector(ws, p, entry)
                } else {
                    summary(p, &a).child(action(p, Tone::Quiet, t!("close-details"), I::X, close))
                };
                crate::ui::dialog_frame(
                    title,
                    card(p, 28.)
                        .w(px(w.min(420.)))
                        .max_h(px((window().height.0 - 40.).max(1.)))
                        .overflow_hidden()
                        .child(scroll().min_h(px(0.)).child(body)),
                    close,
                )
            })
        }));
    }
    view()
        .gap(px(14.))
        .h(px(h.max(if w < 680. { 484. } else { 380. })))
        .child(header)
        .child(columns)
}

fn focused(ws: Workspace, archive: &LoadedArchive) -> Option<&EntryView> {
    let id = ws.focused_entry.get()?;
    archive.entries.iter().find(|e| e.id == id)
}

fn heading(ws: Workspace, p: Palette, w: f32, a: &LoadedArchive, overview: Signal<bool>) -> View {
    let narrow = w < 720.;
    let close = icon_button(p, t!("close-archive"), I::X, move || ws.close());
    let size = human_size(a.source_size);
    let caption = if a.source_complete {
        t!("draft-summary", count = a.entries.len(), size = size)
    } else {
        format!(
            "{size} · {} / {} {}",
            a.loaded_volume_count,
            a.volume_count,
            t!("volumes")
        )
    };
    let mut intro = row()
        .gap(px(if narrow { 10. } else { 16. }))
        .child(
            emblem(
                I::Archive,
                if narrow { 48. } else { 60. },
                p.on_tonal,
                p.tonal,
            )
            .rounded(px(if narrow { 17. } else { 21. })),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .gap(px(2.))
                .child(
                    label(a.name.clone(), if narrow { 24. } else { 32. }, 650, p.ink)
                        .letter_spacing(px(-0.6))
                        .truncate(),
                )
                .child(label(caption, 14., 450, p.muted).truncate()),
        );
    if w < 1010. {
        intro = intro.child(icon_button(p, t!("archive-overview"), I::Info, move || {
            overview.set(true)
        }));
    }
    let mut actions = row().gap(px(10.));
    let edit = action(p, Tone::Tonal, t!("edit-archive"), I::Pencil, move || {
        ws.edit()
    });
    let extract = action(
        p,
        Tone::Filled,
        t!("extract-all"),
        I::ArchiveRestore,
        move || ws.extract(true),
    );
    if narrow {
        intro = intro.child(close);
        actions = actions
            .child(edit.flex_1().px(px(8.)))
            .child(extract.flex_1().px(px(8.)));
    } else {
        intro = intro.flex_1();
        actions = actions.child(edit).child(extract).child(close);
    }
    let head = if narrow { view() } else { row() };
    head.px(px(if narrow { 2. } else { 8. }))
        .py(px(6.))
        .gap(px(14.))
        .flex_shrink_0()
        .child(intro)
        .child(actions)
}

fn toolbar(ws: Workspace, p: Palette, w: f32) -> View {
    let phone = w < 620.;
    let mut search = row()
        .h(px(48.))
        .px(px(14.))
        .gap(px(10.))
        .bg(rgb(p.soft_bg))
        .rounded_full()
        .focus_within(move |s| s.outline(px(2.)).outline_color(rgb(p.accent)))
        .child(icon(I::Search, 22., p.muted))
        .child(
            nsh_core::element::input()
                .flex_1()
                .min_w(px(0.))
                .label(t!("search-archive"))
                .placeholder(t!("search-placeholder"))
                .placeholder_color(rgb(p.muted))
                .value(move || ws.search.get())
                .on_change(move |v: &str| {
                    ws.search.set(v.to_owned());
                    ws.focused_entry.set(None);
                })
                .text_size(px(15.))
                .text_color(rgb(p.ink)),
        )
        .child(dynamic(move || {
            (!ws.search.with(String::is_empty)).then(|| {
                icon_button(p, t!("clear-search"), I::X, move || {
                    ws.search.set(String::new())
                })
                .w(px(36.))
                .h(px(36.))
            })
        }));
    let mut toolbar = row().flex_shrink_0().gap(px(12.));
    if phone {
        search = search.w_full();
    } else {
        search = search.w(px((w * 0.45).min(370.)));
        toolbar = toolbar.child(
            label(t!("archive-contents"), 21., 620, p.ink)
                .letter_spacing(px(-0.4))
                .flex_1(),
        );
    }
    view()
        .flex_shrink_0()
        .p(px(if phone { 12. } else { 20. }))
        .pb(px(0.))
        .child(toolbar.child(search))
        .child(dynamic(move || {
            let n = ws.selected.with(HashSet::len);
            (n > 0).then(|| selection(ws, p, n, w))
        }))
}

fn selection(ws: Workspace, p: Palette, n: usize, w: f32) -> View {
    let mut line = row()
        .mt(px(12.))
        .p(px(6.))
        .gap(px(8.))
        .rounded(px(22.))
        .bg(rgb(p.tonal))
        .child(icon_button(p, t!("clear"), I::X, move || {
            ws.selected.update(HashSet::clear)
        }));
    if w > 540. {
        let size = ws.archive.with(|a| {
            ws.selected.with(|s| {
                a.iter()
                    .flat_map(|a| a.entries.iter())
                    .filter(|e| s.contains(&e.id))
                    .fold(0u64, |n, e| n.saturating_add(e.size))
            })
        });
        line = line.child(
            label(
                format!(
                    "{} · {}",
                    t!("selected-summary", count = n),
                    human_size(size)
                ),
                14.,
                600,
                p.on_tonal,
            )
            .flex_1(),
        );
    }
    let title = format!("{} ({n})", t!("extract-selected"));
    let extract = action(p, Tone::Filled, title, I::Download, move || {
        ws.extract(false)
    });
    line.child(if w > 540. {
        extract
    } else {
        extract.flex_1().px(px(10.))
    })
}

fn select_state(selected: &HashSet<usize>, ids: &[usize]) -> Checked {
    let n = ids.iter().filter(|id| selected.contains(id)).count();
    if n == 0 {
        Checked::False
    } else if n == ids.len() {
        Checked::True
    } else {
        Checked::Mixed
    }
}

fn toggle_group(selected: &mut HashSet<usize>, ids: &[usize]) {
    if select_state(selected, ids) == Checked::True {
        for id in ids {
            selected.remove(id);
        }
    } else {
        selected.extend(ids.iter().copied());
    }
}

fn checkbox(ws: Workspace, p: Palette, title: String, ids: Vec<usize>) -> impl IntoElement {
    let empty = ids.is_empty();
    let ids = std::rc::Rc::new(ids);
    let tracked = ids.clone();
    let state = computed(move || ws.selected.with(|s| select_state(s, &tracked)));
    nsh_base::checkbox()
        .accessibility_label(title)
        .checked(move || state.get() == Checked::True)
        .indeterminate(move || state.get() == Checked::Mixed)
        .disabled(empty)
        .on_change(move |_: &bool| ws.selected.update(|s| toggle_group(s, &ids)))
        .flex_row()
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .rounded_full()
        .hover(move |s| s.bg(rgb(p.control)))
        .active(|s| s.opacity(0.8))
        .w(px(44.))
        .h(px(44.))
        .flex_shrink_0()
        .indicator_style(move |s| {
            s.size(px(19.))
                .rounded(px(5.))
                .border(px(2.))
                .border_color(move || {
                    rgb(if state.get() == Checked::False {
                        p.muted
                    } else {
                        p.accent
                    })
                })
                .items_center()
                .justify_center()
                .bg(move || {
                    if state.get() == Checked::False {
                        rgba(0)
                    } else {
                        rgb(p.accent)
                    }
                })
        })
        .indicator(dynamic(move || match state.get() {
            Checked::True => view().child(icon(I::Check, 16., p.on_accent)),
            Checked::Mixed => view().w(px(10.)).h(px(2.)).bg(rgb(p.on_accent)),
            Checked::False => view(),
        }))
}

fn navigate(ws: Workspace, target: String) {
    batch(|| {
        ws.browse_path.set(target);
        ws.focused_entry.set(None);
    });
}

fn breadcrumb_bar(
    ws: Workspace,
    p: Palette,
    dir: &str,
    search: bool,
    summary: String,
    w: f32,
) -> View {
    let parent = browser::parent_browser_directory(dir);
    let root = t!(if search { "search-results" } else { "root" });
    let mut crumbs = row().gap(px(2.)).child(
        button(root.clone(), move || navigate(ws, String::new()))
            .disabled(search)
            .h(px(40.))
            .px(px(8.))
            .gap(px(6.))
            .rounded(px(20.))
            .hover(move |s| s.bg(rgb(p.soft_bg)))
            .child(icon(
                if search { I::Search } else { I::Home },
                18.,
                p.accent_text,
            ))
            .child(label(root, 14., 600, p.accent_text)),
    );
    if !search {
        for crumb in browser::browser_breadcrumbs(dir) {
            let active = crumb.path == dir;
            crumbs = crumbs.child(icon(I::ChevronRight, 18., p.soft)).child(
                button(crumb.name.clone(), move || navigate(ws, crumb.path.clone()))
                    .h(px(40.))
                    .px(px(8.))
                    .rounded(px(20.))
                    .hover(move |s| s.bg(rgb(p.soft_bg)))
                    .child(label(
                        crumb.name,
                        14.,
                        550,
                        if active { p.ink } else { p.muted },
                    )),
            );
        }
    }
    let mut bar = row()
        .h(px(54.))
        .flex_shrink_0()
        .px(px(if w < 620. { 10. } else { 16. }))
        .gap(px(6.));
    if !dir.is_empty() && !search {
        bar = bar.child(icon_button(p, t!("go-parent-folder"), I::Back, move || {
            navigate(ws, parent.clone())
        }));
    }
    bar = bar.child(
        scroll()
            .horizontal()
            .scrollbar(false)
            .flex_1()
            .min_w(px(0.))
            .label(t!("archive-path"))
            .child(crumbs),
    );
    if w >= 620. {
        bar = bar.child(label(summary, 13., 450, p.muted).pr(px(6.)));
    }
    bar
}

fn table(ws: Workspace, p: Palette, w: f32, a: &LoadedArchive) -> View {
    let compact = w < 680.;
    let dir = ws.browse_path.get();
    let q = ws.search.with(|s| s.trim().to_lowercase());
    let search = !q.is_empty();
    let (folders, files) = browser::build_browser_listing(&a.entries, &dir, &q);
    let selectable = if search {
        files.iter().map(|f| f.id).collect()
    } else {
        browser::entry_ids_in_directory(&a.entries, &dir)
    };
    let summary = t!(
        if search {
            "contents-search-summary"
        } else {
            "contents-summary"
        },
        folders = folders.len(),
        files = files.len()
    );
    let mut head = row()
        .h(px(44.))
        .flex_shrink_0()
        .gap(px(8.))
        .px(px(8.))
        .bg(rgb(p.soft_bg))
        .child(checkbox(ws, p, t!("select-visible"), selectable));
    if compact {
        head = head.child(label(summary.clone(), 13., 500, p.muted).truncate());
    } else {
        for (i, key) in [
            "name",
            "original-size",
            "packed-size",
            "algorithm",
            "volume",
        ]
        .iter()
        .enumerate()
        {
            head = head.child(column(i).child(label(t!(key), 13., 600, p.muted).truncate()));
        }
        head = head.child(view().w(px(16.)));
    }
    let panel = view()
        .flex_1()
        .min_h(px(0.))
        .child(breadcrumb_bar(ws, p, &dir, search, summary, w))
        .child(head);
    if folders.is_empty() && files.is_empty() {
        return panel.child(
            view()
                .flex_1()
                .min_h(px(0.))
                .items_center()
                .justify_center()
                .gap(px(6.))
                .child(emblem(
                    if search { I::SearchX } else { I::FolderOpen },
                    54.,
                    p.on_tonal,
                    p.tonal,
                ))
                .child(label(
                    t!(if search { "no-matches" } else { "empty-folder" }),
                    17.,
                    600,
                    p.ink,
                ))
                .child(label(
                    t!(if search {
                        "no-matches-hint"
                    } else {
                        "empty-folder-hint"
                    }),
                    14.,
                    400,
                    p.muted,
                )),
        );
    }

    // The directory/query projection is immutable for the lifetime of this list.
    // Read Position inside the binding: NSH recycles cells on long scrolls.
    let items: Vec<Row> = folders
        .into_iter()
        .map(Row::Folder)
        .chain(files.into_iter().map(Row::File))
        .collect();
    let len = items.len();
    let rows = stored(items);
    panel.child(
        list(len, move |at| {
            dynamic(move || rows.with(|items| list_row(ws, p, &items[at.index()], compact, search)))
        })
        .estimated_item_size(px(64.))
        .flex_1()
        .min_h(px(0.)),
    )
}

fn column(i: usize) -> View {
    view()
        .w(px(0.))
        .flex_grow([2.1, 0.95, 0.9, 0.88, 1.03][i])
        .min_w(px(0.))
        .pr(px(6.))
}

fn folder_name(e: &EntryView) -> String {
    if e.folder.is_empty() || e.folder == "根目录" {
        t!("root")
    } else {
        e.folder.clone()
    }
}

fn volume(value: u16) -> String {
    if value == 0 {
        t!("main-volume")
    } else {
        t!("volume-value", number = value)
    }
}

fn packed_size(value: Option<u64>) -> String {
    value
        .map(human_size)
        .unwrap_or_else(|| t!("pending-generation"))
}

enum Row {
    Folder(FolderView),
    File(EntryView),
}

fn list_row(ws: Workspace, p: Palette, item: &Row, compact: bool, search: bool) -> View {
    let folder = matches!(item, Row::Folder(_));
    let (
        name,
        subtitle,
        original,
        packed,
        method,
        volume_label,
        ids,
        entry_id,
        select_label,
        open_label,
        symbol,
    ) = match item {
        Row::Folder(f) => (
            f.name.clone(),
            t!("folder-file-count", count = f.file_count),
            f.size,
            f.packed_size,
            t!("folder"),
            None,
            f.entry_ids.clone(),
            None,
            t!("select-folder", name = f.name),
            t!("open-folder", name = f.name),
            I::Folder,
        ),
        Row::File(e) => (
            e.name.clone(),
            folder_name(e),
            e.size,
            e.packed_size,
            e.compression.to_string().to_uppercase(),
            Some(volume(e.volume)),
            vec![e.id],
            Some(e.id),
            t!("select-file", name = e.path),
            e.path.clone(),
            icon_for_file(&e.name),
        ),
    };
    let path = match item {
        Row::Folder(f) => Some(f.path.clone()),
        Row::File(_) => None,
    };
    let active = move || entry_id.is_some() && ws.focused_entry.get() == entry_id;
    let first = human_size(original);
    let second = packed_size(packed);
    let mut texts = view()
        .flex_1()
        .min_w(px(0.))
        .gap(px(2.))
        .child(label(name, 15., 550, p.ink).truncate());
    if compact || search || folder {
        let sub = if compact {
            if folder {
                format!("{subtitle} · {first}")
            } else if search {
                format!("{subtitle} · {first} · {method}")
            } else {
                format!("{first} → {second} · {method}")
            }
        } else {
            subtitle
        };
        texts = texts.child(label(sub, 13., 400, p.muted).truncate());
    }
    let name_cell = row()
        .gap(px(12.))
        .child(file_emblem(p, symbol, 38.))
        .child(texts);
    let mut open = button(open_label, move || {
        if let Some(path) = &path {
            navigate(ws, path.clone())
        } else {
            ws.focused_entry.set(entry_id)
        }
    })
    .flex_1()
    .gap(px(8.))
    .min_h(px(64.))
    .justify_start();
    if compact {
        open = open.child(name_cell.flex_1());
    } else {
        open = open
            .child(column(0).child(name_cell))
            .child(column(1).child(label(first, 14., 450, p.body).truncate()))
            .child(column(2).child(label(second, 14., 450, p.body).truncate()))
            .child(
                column(3).items_start().child(
                    view()
                        .rounded(px(9.))
                        .px(px(9.))
                        .py(px(5.))
                        .bg(rgb(if folder { p.amber } else { p.mint }))
                        .child(
                            label(
                                method,
                                12.,
                                650,
                                if folder { p.on_amber } else { p.on_mint },
                            )
                            .truncate(),
                        ),
                ),
            )
            .child(column(4).child(
                label(volume_label.unwrap_or_else(|| "—".into()), 13., 450, p.body).truncate(),
            ));
    }
    row()
        .w_full()
        .px(px(8.))
        .gap(px(8.))
        .bg(move || rgb(if active() { p.tonal } else { p.surface }))
        .border_b_1()
        .border_color(rgb(p.soft_bg))
        .hover(move |s| s.bg(rgb(p.soft_bg)))
        .child(checkbox(ws, p, select_label, ids))
        .child(open.child(icon(
            if folder { I::ChevronRight } else { I::Info },
            16.,
            p.soft,
        )))
}

fn detail(p: Palette, key: &str, value: String) -> View {
    row()
        .min_h(px(42.))
        .gap(px(10.))
        .py(px(6.))
        .border_b_1()
        .border_color(rgb(p.line))
        .child(label(t!(key), 14., 400, p.muted).flex_1())
        .child(
            label(value, 14., 600, p.ink)
                .max_w(relative(0.56))
                .text_right(),
        )
}

fn ratio(p: Palette, packed: Option<u64>, original: u64) -> View {
    let percent = packed
        .filter(|_| original > 0)
        .map(|v| ratio_percent(v, original));
    let (value, note) = match percent {
        None if packed.is_none() => (t!("pending-generation"), t!("ratio-note")),
        None => ("—".to_string(), t!("ratio-note")),
        Some(n) if n > 100 => (format!("{n}%"), t!("larger-size", percent = n - 100)),
        Some(n) => (format!("{n}%"), t!("saved-space", percent = 100 - n)),
    };
    let more = percent.is_some_and(|n| n > 100);
    let (bg, fg) = if more {
        (p.amber, p.on_amber)
    } else {
        (p.mint, p.on_mint)
    };
    view()
        .rounded(px(22.))
        .p(px(18.))
        .bg(rgb(bg))
        .gap(px(6.))
        .child(label(t!("compression-ratio"), 14., 550, fg))
        .child(label(value, 32., 670, fg).letter_spacing(px(-0.5)))
        .child(
            view()
                .h(px(8.))
                .rounded_full()
                .my(px(3.))
                .bg(rgba((fg << 8) | 32))
                .child(
                    view()
                        .h_full()
                        .w(relative(percent.unwrap_or_default().min(100) as f32 / 100.))
                        .rounded_full()
                        .bg(rgb(fg)),
                ),
        )
        .child(label(note, 13., 500, fg))
}

fn summary(p: Palette, a: &LoadedArchive) -> View {
    let volumes = if a.source_complete {
        a.volume_count.to_string()
    } else {
        format!("{} / {}", a.loaded_volume_count, a.volume_count)
    };
    card(p, 28.)
        .p(px(20.))
        .gap(px(14.))
        .child(
            row()
                .gap(px(10.))
                .child(icon(I::Info, 23., p.accent_text))
                .child(label(t!("archive-overview"), 19., 620, p.ink)),
        )
        .child(ratio(
            p,
            a.source_complete.then_some(a.source_size),
            a.unpacked_size,
        ))
        .child(
            view()
                .child(detail(p, "archive-size", human_size(a.source_size)))
                .child(detail(p, "unpacked", human_size(a.unpacked_size)))
                .child(detail(p, "files", a.entries.len().to_string()))
                .child(detail(p, "volumes", volumes))
                .child(detail(p, "chunks", a.chunk_count.to_string())),
        )
        .child(label(t!("browse-hint"), 13., 450, p.muted))
}

fn inspector(ws: Workspace, p: Palette, e: &EntryView) -> View {
    card(p, 28.)
        .p(px(20.))
        .gap(px(12.))
        .child(
            row()
                .child(label(t!("file-details"), 19., 620, p.ink).flex_1())
                .child(icon_button(p, t!("close-details"), I::X, move || {
                    ws.focused_entry.set(None)
                })),
        )
        .child(
            row()
                .gap(px(12.))
                .child(file_emblem(p, icon_for_file(&e.name), 46.))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .child(label(e.name.clone(), 16., 600, p.ink).truncate())
                        .child(label(folder_name(e), 13., 400, p.muted).truncate()),
                ),
        )
        .child(ratio(p, e.packed_size, e.size))
        .child(
            view()
                .child(detail(p, "original-size", human_size(e.size)))
                .child(detail(p, "packed-size", packed_size(e.packed_size)))
                .child(detail(
                    p,
                    "compression-algorithm",
                    e.compression.to_string().to_uppercase(),
                ))
                .child(detail(p, "chunks", e.chunks.to_string()))
                .child(detail(p, "volume", volume(e.volume))),
        )
        .child(
            view()
                .p(px(12.))
                .rounded(px(16.))
                .bg(rgb(p.soft_bg))
                .gap(px(5.))
                .child(label(t!("archive-path"), 13., 500, p.muted))
                .child(label(e.path.clone(), 13., 450, p.ink).font_family("monospace")),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_folder_and_search_selections_preserve_unrelated_entries() {
        let mut s = HashSet::from([1, 9]);
        assert_eq!(select_state(&s, &[1, 2]), Checked::Mixed);
        toggle_group(&mut s, &[1, 2]);
        assert_eq!(s, HashSet::from([1, 2, 9]));
        assert_eq!(select_state(&s, &[1, 2]), Checked::True);
        toggle_group(&mut s, &[1, 2]);
        assert_eq!(s, HashSet::from([9]));
        assert_eq!(select_state(&s, &[]), Checked::False);
        toggle_group(&mut s, &[]);
        assert_eq!(s, HashSet::from([9]));
    }
}
