use super::*;
use iced::widget::column;
use pixels::Ink;

/// A button of the column beside an app's name, as wide as the column.
fn wide<'a>(label: impl text::IntoFragment<'a>, style: ButtonStyle, main: bool) -> iced::widget::Button<'a, Message> {
    button(
        text(label)
            .size(if main { 14.5 } else { 13.5 })
            .font(style::MEDIUM)
            .width(FILL)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(FILL)
    .height(if main { 40 } else { 36 })
    .padding([0, 12])
    .style(style)
}

/// A fact about an app in a small box: its kind, its category.
fn chip<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content).padding([2, 8]).style(style::chip).into()
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A stable number for an app, so its art looks the same every time.
fn seed(id: &str) -> u32 {
    id.bytes()
        .fold(2_166_136_261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619))
}

impl Rustyard {
    /// The single Install / Update / Open control for an application.
    pub(super) fn action<'a>(&'a self, app: &'a App) -> Element<'a, Message> {
        let id = app.id().to_string();
        if let Some(state) = self.busy_label(app.id()) {
            return muted(state).size(13).into();
        }
        if app.manifest.kind != Kind::Application {
            return badge(app.manifest.kind.label(), Tone::Neutral);
        }
        if self.receipt(&id).is_some() {
            if self.updates().iter().any(|u| u.id == id) {
                return small("Update", style::primary)
                    .width(84)
                    .on_press(Message::Install(vec![id], Intent::Update))
                    .into();
            }
            return small("Open", style::secondary)
                .width(84)
                .on_press(Message::Launch(id))
                .into();
        }
        let available = app.supports(self.host.platform.os) || matches!(self.plans.get(&id), Some(Ok(_)));
        if !available {
            return faint(format!("Not for {}", self.host.platform.os.label()))
                .size(12)
                .into();
        }
        small("Install", style::secondary)
            .width(84)
            .on_press(Message::Install(vec![id], Intent::Copy))
            .into()
    }

    pub(super) fn platforms<'a>(&'a self, app: &'a App) -> Element<'a, Message> {
        let here = self.host.platform.os;
        let mut r = row![].spacing(12);
        for os in Os::ALL {
            let label = os.label();
            r = r.push(if app.supports(os) {
                if os == here {
                    text(format!("{label} · this computer"))
                        .size(13.5)
                        .font(style::SEMIBOLD)
                        .style(|t: &Theme| text::Style {
                            color: Some(style::accent(t)),
                        })
                } else {
                    muted(label).size(13.5)
                }
            } else {
                faint(label).size(13.5)
            });
        }
        r.wrap().into()
    }

    /// A row of the list of applications on Discover.
    pub(super) fn card<'a>(&'a self, app: &'a App, replaces: Option<(String, Relation)>) -> Element<'a, Message> {
        let replaces = replaces.or_else(|| {
            app.manifest
                .alternatives_to
                .first()
                .map(|a| (self.index.incumbent_name(a.name()).to_string(), a.relation()))
        });
        let mut title = row![text(app.manifest.name.clone()).size(15).font(style::SEMIBOLD)]
            .spacing(8)
            .align_y(Alignment::Center);
        if let Some((name, rel)) = replaces {
            title = title.push(
                faint(match rel {
                    Relation::Direct => format!("replaces {name}"),
                    Relation::Partial => format!("alternative to {name}"),
                })
                .size(13),
            );
        }
        if app.unofficial().is_some() {
            title = title.push(pill("Unofficial", Tone::Warn));
        }
        if app.partial_rust() {
            title = title.push(partly_rust(app));
        }
        if app.new_project() {
            title = title.push(pill("New project", Tone::Warn));
        }
        if self.receipt(app.id()).is_some() {
            title = title.push(badge("Installed", Tone::Patina));
        }
        let mut desc = app.description().to_string();
        if desc.chars().count() > 120 {
            desc = desc.chars().take(119).collect::<String>() + "…";
        }
        // Platforms and versions are left to the app's page.
        let info = row![
            self.framed(app.id(), &app.manifest.name, 40.0),
            column![title.wrap(), muted(desc).size(13)].spacing(2).width(FILL)
        ]
        .spacing(14)
        .align_y(Alignment::Center);
        // The whole row opens the app; the action button inside takes its
        // own clicks first.
        button(
            row![
                info,
                container(self.stars(app.meta.stars)).width(64).align_x(Alignment::End),
                self.action(app)
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        )
        .padding([12, 8])
        .width(FILL)
        .style(style::row)
        .on_press(Message::Open(app.id().to_string()))
        .into()
    }

    pub(super) fn stars<'a>(&self, n: u64) -> Element<'a, Message> {
        let theme = self.theme();
        rich_text![
            span::<(), _>("★ ").color(style::ORANGE),
            span(short_number(n)).color(style::muted(&theme))
        ]
        .size(12.5)
        .into()
    }

    pub(super) fn local_swaps(&self) -> Option<Element<'_, Message>> {
        let os = self.host.platform.os;
        let found: Vec<(&str, &App, Relation, bool)> = self
            .found
            .as_ref()?
            .iter()
            .filter_map(|f| {
                f.alternatives.iter().find_map(|(id, rel, note)| {
                    let app = self.index.app(id)?;
                    (app.manifest.kind == Kind::Application && app.supports(os)).then_some((
                        f.incumbent.as_str(),
                        app,
                        *rel,
                        note.is_some(),
                    ))
                })
            })
            .collect();
        if found.is_empty() {
            return None;
        }
        // One row per app, however many of the tools here it stands in for
        // (ripgrep for grep, ag and ack). Like Replace, a row shows the
        // direct matches when there are any.
        let mut entries: Vec<(String, &App, Relation, bool)> = Vec::new();
        for (_, app, ..) in &found {
            if entries.iter().any(|(_, a, ..)| a.id() == app.id()) {
                continue;
            }
            let mine: Vec<_> = found.iter().filter(|(_, a, ..)| a.id() == app.id()).collect();
            let rel = if mine.iter().any(|(_, _, r, _)| *r == Relation::Direct) {
                Relation::Direct
            } else {
                Relation::Partial
            };
            let mine: Vec<_> = mine.into_iter().filter(|(_, _, r, _)| *r == rel).collect();
            let names = mine.iter().map(|(inc, ..)| *inc).collect::<Vec<_>>().join(", ");
            entries.push((names, *app, rel, mine.iter().any(|(.., caveat)| *caveat)));
        }
        let todo: Vec<String> = entries
            .iter()
            // Partial ones, and those with a caveat, deserve a look one by one.
            .filter(|(_, a, rel, caveat)| *rel == Relation::Direct && !caveat && self.replaceable(a))
            .map(|(_, a, ..)| a.id().to_string())
            .filter(|id| self.receipt(id).is_none() && !self.busy.contains_key(id.as_str()))
            .collect();
        // eza and lsd both stand in for ls: the first keeps it, and the other
        // is left for the user to replace or install on its own.
        let todo = takeover::one_owner(todo.into_iter().map(|id| {
            let names = self.old_names(&id);
            (id, names)
        }));
        let n = todo.len();
        // Say exactly what the button takes over, in the names typed today.
        let mut swaps: Vec<String> = todo
            .iter()
            .filter_map(|id| {
                let app = self.index.app(id)?;
                Some(format!(
                    "{} \u{2192} {}",
                    self.old_names(id).join(", "),
                    app.manifest.name
                ))
            })
            .collect();
        swaps.sort_by_key(|s| s.to_lowercase());
        const LISTED: usize = 6;
        let mut why = swaps.iter().take(LISTED).cloned().collect::<Vec<_>>().join("\n");
        if swaps.len() > LISTED {
            why.push_str(&format!("\nand {} more", swaps.len() - LISTED));
        }
        if entries.len() > n {
            why.push_str("\n\nThe rest work differently or come with a note, so they are replaced one at a time.");
        }
        const COLUMN_WIDTH: f32 = 380.0;
        let page = self.page_width();
        let cols = ((page / COLUMN_WIDTH) as usize).clamp(1, 2);
        // Two rows here; the full list is on Oxidize.
        let shown = (cols * 2).min(entries.len());
        let mut head = row![
            group_title(&match found.len() {
                1 => "1 tool on this computer has a Rust alternative.".to_string(),
                n => format!("{n} tools on this computer have a Rust alternative."),
            })
            .width(FILL)
        ]
        .spacing(16)
        .align_y(Alignment::Center);
        head = head.push(
            button(text(format!("See all {}", found.len())).size(14).font(style::SEMIBOLD))
                .padding(0)
                .style(style::link)
                .on_press(Message::Nav(Page::Oxidize)),
        );
        if n > 0 {
            head = head.push(
                tooltip(
                    button(
                        text(format!("Replace all ({n})"))
                            .size(13.5)
                            .font(style::MEDIUM)
                            .align_y(Alignment::Center),
                    )
                    .height(34)
                    .padding([0, 14])
                    .style(style::primary)
                    .on_press(Message::Install(todo, Intent::Replace)),
                    container(text(why).size(12))
                        .padding([7, 10])
                        .max_width(320)
                        .style(style::hint),
                    tooltip::Position::Bottom,
                )
                .gap(6)
                .snap_within_viewport(true),
            );
        }
        let entry = |(inc, app, rel, _): &(String, &App, Relation, bool)| -> Element<'_, Message> {
            let id = app.id().to_string();
            let control: Element<'_, Message> = if let Some(state) = self.busy_label(app.id()) {
                muted(state).size(12).into()
            } else if self.receipt(&id).is_some_and(|r| !r.replaces.is_empty()) {
                badge("Replaced", Tone::Patina)
            } else if !self.replaceable(app) && self.receipt(&id).is_some() {
                badge("Installed", Tone::Patina)
            } else if !self.replaceable(app) {
                // A windowed program has no name in the terminal to take over.
                small("Install", style::secondary)
                    .on_press(Message::Install(vec![id.clone()], Intent::Copy))
                    .into()
            } else {
                tooltip(
                    small("Replace", style::secondary).on_press(Message::Install(vec![id.clone()], Intent::Replace)),
                    container(text(format!("Takes over {}", self.old_names(&id).join(", "))).size(12))
                        .padding([7, 10])
                        .style(style::hint),
                    tooltip::Position::Top,
                )
                .gap(6)
                .into()
            };
            // The whole row opens the app; the control sits at its end.
            let swap = row![
                muted(inc.to_string()).size(13).font(style::MONO),
                faint("\u{2192}").size(13),
                self.framed(app.id(), &app.manifest.name, 26.0),
                text(app.manifest.name.clone()).size(15).font(style::SEMIBOLD),
                fit(*rel),
                Space::new().width(FILL),
                control,
            ]
            .spacing(9)
            .align_y(Alignment::Center);
            column![
                button(swap)
                    .padding([10, 4])
                    .width(FILL)
                    .style(style::row)
                    .on_press(Message::Open(id)),
                hairline(),
            ]
            .width(FILL)
            .into()
        };
        let mut grid = column![hairline()];
        for chunk in entries[..shown].chunks(cols) {
            let mut r = row![].spacing(32);
            for e in chunk {
                r = r.push(entry(e));
            }
            for _ in chunk.len()..cols {
                r = r.push(Space::new().width(FILL));
            }
            grid = grid.push(r);
        }
        Some(column![head, grid].spacing(14).into())
    }

    /// Featured swaps: what people replace most, each a shortcut to the
    /// alternative's page, with the website's pixel dissolve along the top.
    pub(super) fn swaps(&self) -> Element<'_, Message> {
        let mut r = row![].spacing(12);
        for id in FEATURED {
            let Some(inc) = self.index.incumbent(id) else { continue };
            let Some((app, rel, _)) = self
                .index
                .alternatives_for(inc)
                .into_iter()
                .find(|(a, ..)| !a.partial_rust())
            else {
                continue;
            };
            let ink = Ink::for_category(app.manifest.category.as_deref());
            let body = column![
                rich_text![span::<(), _>(inc.name.clone()).strikethrough(true)]
                    .size(13)
                    .style(|t: &Theme| text::Style {
                        color: Some(style::faint(t)),
                    }),
                text(app.manifest.name.clone()).size(20).font(style::SEMIBOLD),
                relation(rel),
            ]
            .spacing(6);
            let card = column![
                pixels::dissolve(ink, seed(app.id()))
                    .corner(style::CARD_RADIUS)
                    .on_paper(),
                container(body).padding(iced::Padding {
                    top: 10.0,
                    right: 18.0,
                    bottom: 18.0,
                    left: 18.0,
                }),
            ];
            r = r.push(
                button(card)
                    .width(FILL)
                    .padding(0)
                    .style(style::swap)
                    .on_press(Message::Open(app.id().to_string())),
            );
        }
        r.into()
    }

    /// The category chips over the list: all, then each category with how
    /// many of the apps listed are in it.
    fn categories<'a>(&self, hits: &[search::Hit<'_>]) -> Option<Element<'a, Message>> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for h in hits {
            let Some(c) = &h.app.manifest.category else { continue };
            match counts.iter_mut().find(|(name, _)| name == c) {
                Some((_, n)) => *n += 1,
                None => counts.push((c.clone(), 1)),
            }
        }
        if let Some(c) = &self.category
            && !counts.iter().any(|(name, _)| name == c)
        {
            counts.push((c.clone(), 0));
        }
        if counts.len() < 2 && self.category.is_none() {
            return None;
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let chip = |label: String, n: usize, pick: Option<String>| {
            let active = self.category == pick;
            button(
                row![
                    text(label).size(13),
                    text(n.to_string()).size(12).style(move |t: &Theme| text::Style {
                        color: Some(if active {
                            style::forge(t).on_ink
                        } else {
                            style::faint(t)
                        }),
                    }),
                ]
                .spacing(7)
                .height(FILL)
                .align_y(Alignment::Center),
            )
            .height(32)
            .padding([0, 11])
            .style(style::filter(active))
            .on_press(Message::Category(pick))
        };
        let mut r = row![chip("All".into(), hits.len(), None)].spacing(6);
        for (c, n) in counts {
            r = r.push(chip(capitalize(&c), n, Some(c)));
        }
        Some(r.wrap().vertical_spacing(6).into())
    }

    /// Whether Discover lists `app` under the category picked.
    pub(super) fn in_category(&self, app: &App) -> bool {
        self.category
            .as_deref()
            .is_none_or(|c| app.manifest.category.as_deref() == Some(c))
    }

    pub(super) fn discover(&self) -> Element<'_, Message> {
        let all = search::search(&self.index, &self.query, Some(self.host.platform.os));
        let chips = self.categories(&all);
        let unfiltered = all.len();
        let hits: Vec<_> = all.into_iter().filter(|h| self.in_category(h.app)).collect();
        let category = self.category.as_deref().map(capitalize);
        let search_box = container(
            text_input("Search a program you use, like VS Code, grep or tmux", &self.query)
                .on_input(Message::Query)
                .padding([15, 16])
                .size(16)
                .style(style::search),
        )
        .style(style::search_shadow);
        // "Rust" in the logo orange, its "R" being the Rust logo, as tall as
        // "ust" and on the same baseline (see HEADLINE_LOGO).
        let headline = row![
            headline_word("There’s a", None),
            row![
                container(
                    img::Image::new(RUST_LOGO.clone())
                        .width(HEADLINE_LOGO)
                        .height(HEADLINE_LOGO)
                )
                .padding(iced::Padding {
                    top: HEADLINE_LOGO_TOP,
                    ..iced::Padding::ZERO
                }),
                headline_word("ust", Some(style::ORANGE)),
            ],
            headline_word("alternative for that.", None),
        ]
        .spacing(10)
        .align_y(Alignment::Start)
        .wrap();
        let own = self.query.is_empty().then(|| self.own_update_row()).flatten();
        let mut col = column![column![own, headline, search_box].spacing(16)].spacing(32);
        if self.query.is_empty() {
            col = col.push(pixels::yard(11));
        }
        // A copy run from a download is offered a lasting home instead.
        if self.installable && !self.config.start_menu_answered && self.query.is_empty() {
            col = col.push(panel(
                row![
                    muted(
                        "Install Rustyard on this computer, so it stays in the Start menu and Windows search finds it."
                    )
                    .size(13)
                    .width(FILL),
                    button(text("Not now").size(13))
                        .padding([6, 14])
                        .style(style::secondary)
                        .on_press(Message::SkipStartMenu),
                    button(text("Install").size(13).font(style::SEMIBOLD))
                        .padding([6, 14])
                        .style(style::primary)
                        .on_press(Message::InstallSelf),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ));
        } else if self.start_menu == Some(Own::Missing) && !self.config.start_menu_answered && self.query.is_empty() {
            col = col.push(panel(
                row![
                    muted("Add Rustyard to the Start menu, so you can search for it?")
                        .size(13)
                        .width(FILL),
                    button(text("Not now").size(13))
                        .padding([6, 14])
                        .style(style::secondary)
                        .on_press(Message::SkipStartMenu),
                    button(text("Add").size(13).font(style::SEMIBOLD))
                        .padding([6, 14])
                        .style(style::primary)
                        .on_press(Message::StartMenu(true)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ));
        }
        if self.query.is_empty() {
            col = col.push(match self.local_swaps() {
                Some(local) => local,
                None => column![group_title("Popular swaps"), self.swaps()].spacing(14).into(),
            });
        }
        let count = hits.len();
        let header: Element<'_, Message> = if self.query.is_empty() {
            row![
                group_title(category.as_deref().unwrap_or("All applications")),
                text(format!("· {count}"))
                    .size(22)
                    .font(style::SEMIBOLD)
                    .line_height(1.2)
                    .style(|t: &Theme| text::Style {
                        color: Some(style::faint(t)),
                    }),
            ]
            .spacing(7)
            .into()
        } else if hits.is_empty()
            && unfiltered > 0
            && let Some(c) = &category
        {
            muted(format!("No {c} apps match “{}”. Pick All to see the rest.", self.query))
                .size(14)
                .into()
        } else if hits.is_empty() {
            muted(format!(
                "Nothing found for “{}”. Try what the software does, like “search” or “terminal”.",
                self.query
            ))
            .size(14)
            .into()
        } else {
            group_title(&match &category {
                Some(c) => format!("{count} results for “{}” in {c}", self.query),
                None => format!("{count} results for “{}”", self.query),
            })
            .into()
        };
        let rows: Vec<Element<'_, Message>> = hits
            .into_iter()
            .take(self.shown)
            .map(|h| self.card(h.app, h.replaces))
            .collect();
        let mut section = column![header, chips].spacing(14);
        if !rows.is_empty() {
            section = section.push(list(rows, 0));
        }
        if count > self.shown {
            section = section.push(
                container(
                    button(text(format!("Show all {count}")).size(13).font(style::MEDIUM))
                        .padding([7, 16])
                        .style(style::secondary)
                        .on_press(Message::More),
                )
                .center_x(FILL)
                .padding([8, 0]),
            );
        }
        col.push(section).into()
    }

    fn back_label(&self) -> &'static str {
        match self.page {
            Page::Discover => "Discover",
            Page::Installed => "Installed",
            Page::Updates => "Updates",
            Page::Oxidize => "Oxidize",
            Page::Settings => "Settings",
            Page::Port => "Oxidize your app",
        }
    }

    /// The buttons beside an app's name: the main step first, in ink.
    fn detail_actions<'a>(&'a self, app: &'a App) -> Element<'a, Message> {
        let id = app.id();
        let receipt = self.receipt(id);
        let mut col = column![].spacing(8).width(190);
        if let Some(state) = self.busy_label(id) {
            col = col.push(container(muted(state).size(13)).center_x(FILL).padding([10, 0]));
        } else {
            let offer =
                app.manifest.kind == Kind::Application && app.supports(self.host.platform.os) && self.replaceable(app);
            let update = receipt.is_some() && self.updates().iter().any(|u| u.id == id);
            if offer {
                col = col.push(
                    wide(
                        format!("Replace {}", self.old_names(id).join(", ")),
                        style::primary,
                        true,
                    )
                    .on_press(Message::Install(vec![id.into()], Intent::Replace)),
                );
                col = col.push(match (receipt, update) {
                    (None, _) => wide("Install copy", style::secondary, false)
                        .on_press(Message::Install(vec![id.into()], Intent::Copy)),
                    (Some(_), true) => wide("Update", style::secondary, false)
                        .on_press(Message::Install(vec![id.into()], Intent::Update)),
                    (Some(_), false) => wide("Open", style::secondary, false).on_press(Message::Launch(id.into())),
                });
            } else if app.manifest.kind != Kind::Application {
                col = col.push(container(badge(app.manifest.kind.label(), Tone::Neutral)).center_x(FILL));
            } else if receipt.is_some() {
                if update {
                    col = col.push(
                        wide("Update", style::primary, true)
                            .on_press(Message::Install(vec![id.into()], Intent::Update)),
                    );
                    col = col.push(wide("Open", style::secondary, false).on_press(Message::Launch(id.into())));
                } else {
                    col = col.push(wide("Open", style::primary, true).on_press(Message::Launch(id.into())));
                }
            } else if app.supports(self.host.platform.os) || matches!(self.plans.get(id), Some(Ok(_))) {
                col = col.push(
                    wide("Install", style::primary, true).on_press(Message::Install(vec![id.into()], Intent::Copy)),
                );
            } else {
                col = col.push(
                    container(faint(format!("Not for {}", self.host.platform.os.label())).size(13))
                        .center_x(FILL)
                        .padding([10, 0]),
                );
            }
            if receipt.is_some() {
                col = col.push(wide("Uninstall", style::danger, false).on_press(Message::AskUninstall(id.into())));
            }
        }
        col = col.push(
            wide(star_label("★ Star", app.meta.stars), style::secondary, false)
                .on_press(Message::Url(app.manifest.repository.clone())),
        );
        if let Some(h) = &app.meta.homepage {
            col = col.push(wide("Website", style::secondary, false).on_press(Message::Url(h.clone())));
        }
        col.into()
    }

    pub(super) fn detail_view(&self, id: &str) -> Element<'_, Message> {
        let back = button(text(format!("\u{2190} {}", self.back_label())).size(13.5))
            .padding([6, 10])
            .style(style::quiet)
            .on_press(Message::Back);
        let Some(app) = self.index.app(id) else {
            return column![back, muted("This application is no longer in the registry.")]
                .spacing(16)
                .into();
        };
        let receipt = self.receipt(id);
        let first = app.manifest.alternatives_to.first();

        let mut chips = row![chip(text(app.manifest.kind.label()).size(12.5))]
            .spacing(6)
            .align_y(Alignment::Center);
        if let Some(c) = &app.manifest.category {
            chips = chips.push(chip(text(capitalize(c)).size(12.5)));
        }
        if let Some(alt) = first {
            let direct = alt.relation() == Relation::Direct;
            let name = self.index.incumbent_name(alt.name());
            let words = if direct {
                format!("Replaces {name}")
            } else {
                format!("Partial alternative to {name}")
            };
            chips = chips.push(chip(
                row![
                    container(Space::new())
                        .width(7)
                        .height(7)
                        .style(style::relation_dot(direct)),
                    text(words).size(12.5).style(move |t: &Theme| text::Style {
                        color: Some(style::relation(t, direct)),
                    }),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ));
        }
        if app.meta.archived {
            chips = chips.push(pill("Archived", Tone::Warn));
        }
        if app.unofficial().is_some() {
            chips = chips.push(pill("Unofficial", Tone::Warn));
        }
        if app.partial_rust() {
            chips = chips.push(partly_rust(app));
        }
        if app.new_project() {
            chips = chips.push(pill("New project", Tone::Warn));
        }
        let mut about = column![
            text(app.manifest.name.clone())
                .size(40)
                .font(style::SEMIBOLD)
                .line_height(1.05),
            chips.wrap().vertical_spacing(6),
            muted(app.description()).size(15),
        ]
        .spacing(8)
        .width(FILL);
        if let Some(note) = app.unofficial_note() {
            about = about.push(badge(note, Tone::Warn));
        }
        if let Some(note) = app.partial_rust_note() {
            about = about.push(
                container(text(note).size(13))
                    .padding([6, 10])
                    .style(style::tint(Tone::Rust)),
            );
        }
        if let Some(note) = app.new_project_note() {
            about = about.push(
                container(text(note).size(13))
                    .padding([6, 10])
                    .style(style::tint(Tone::Warn)),
            );
        }
        about = about.push(receipt.filter(|r| !r.replaces.is_empty()).map(|r| self.replaced(r)));
        let stack_columns = self.page_width() < 700.0;
        let header: Element<'_, Message> = if stack_columns {
            column![
                row![self.framed(app.id(), &app.manifest.name, 80.0), about]
                    .spacing(22)
                    .align_y(Alignment::Start),
                self.detail_actions(app),
            ]
            .spacing(16)
            .into()
        } else {
            row![
                self.framed(app.id(), &app.manifest.name, 80.0),
                about,
                self.detail_actions(app),
            ]
            .spacing(22)
            .align_y(Alignment::Start)
            .into()
        };

        let mut replaces = column![caps("What it replaces"), hairline()].spacing(0);
        if app.manifest.alternatives_to.is_empty() {
            replaces = replaces
                .push(container(muted("No mapping listed.").size(13.5)).padding([14, 2]))
                .push(hairline());
        }
        for alt in &app.manifest.alternatives_to {
            let mut c = column![
                row![
                    text(self.index.incumbent_name(alt.name()).to_string())
                        .size(16)
                        .font(style::SEMIBOLD)
                        .width(FILL),
                    fit(alt.relation())
                ]
                .spacing(10)
                .align_y(Alignment::Center)
            ]
            .spacing(4);
            if let Some(n) = alt.notes() {
                c = c.push(muted(n.to_string()).size(13.5));
            }
            replaces = replaces
                .push(container(c).padding([14, 2]).width(FILL))
                .push(hairline());
        }
        // Someone who has it is the most likely to star it.
        if receipt.is_some() {
            replaces = replaces.push(
                container(
                    row![
                        muted(format!(
                            "Using {}? A star on GitHub tells its developers it helped.",
                            app.manifest.name
                        ))
                        .size(13),
                        button(text("Star it").size(13).font(style::SEMIBOLD))
                            .padding(0)
                            .style(style::link)
                            .on_press(Message::Url(app.manifest.repository.clone())),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .wrap(),
                )
                .padding(iced::Padding::ZERO.top(12)),
            );
        }

        let fact = |k: &'static str, v: Element<'static, Message>| -> Element<'static, Message> {
            column![
                row![faint(k).size(13).width(130), v]
                    .spacing(8)
                    .padding([9, 2])
                    .align_y(Alignment::Center),
                soft_line(),
            ]
            .into()
        };
        let value = |s: String| -> Element<'static, Message> { text(s).size(13.5).into() };
        let mut facts = column![
            caps("Details"),
            hairline(),
            fact(
                "Latest version",
                value(
                    app.meta
                        .latest_version
                        .as_deref()
                        .map(version::display)
                        .unwrap_or("–")
                        .to_string()
                )
            ),
            fact(
                "Installed",
                value(
                    receipt
                        .map(|r| match &r.method {
                            Method::Package { manager, .. } => format!("With {}", manager.label()),
                            _ => version::display(&r.version).to_string(),
                        })
                        .unwrap_or_else(|| "No".into())
                )
            ),
            fact("Rust share", value(format!("{}% of the code", app.meta.rust_percent))),
            fact("GitHub stars", value(thousands(app.meta.stars))),
            fact("License", value(app.meta.license.clone().unwrap_or_else(|| "–".into()))),
            fact(
                "Source code",
                button(text(app.manifest.repository.trim_start_matches("https://").to_string()).size(13.5))
                    .padding(0)
                    .style(style::link)
                    .on_press(Message::Url(app.manifest.repository.clone()))
                    .into()
            ),
            fact(
                "Last activity",
                value(
                    app.meta
                        .pushed_at
                        .as_deref()
                        .map(|d| d.get(..10).unwrap_or(d))
                        .unwrap_or("–")
                        .to_string()
                )
            ),
        ];
        let managers = app.manifest.managers();
        if !managers.is_empty() {
            let (here, other): (Vec<Manager>, Vec<Manager>) = managers.into_iter().partition(|m| self.host.has(*m));
            let names = |v: Vec<Manager>| v.iter().map(|m| m.label()).collect::<Vec<_>>().join(", ");
            let mut which = column![].spacing(4);
            if !here.is_empty() {
                which = which.push(
                    row![text(names(here)).size(13.5), badge("On this computer", Tone::Patina)]
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .wrap(),
                );
            }
            if !other.is_empty() {
                which = which.push(muted(names(other)).size(13.5));
            }
            facts = facts.push(fact("Package managers", which.into()));
        }
        facts = facts.push(column![
            row![faint("Platforms").size(13).width(130), self.platforms(app)]
                .spacing(8)
                .padding([9, 2])
                .align_y(Alignment::Center),
            soft_line(),
        ]);

        let tech_toggle = button(
            text(if self.show_tech {
                "Hide technical details"
            } else {
                "Show technical details"
            })
            .size(13)
            .font(style::SEMIBOLD),
        )
        .style(style::link)
        .padding(0)
        .on_press(Message::ToggleTech);
        let installs = column![
            caps("How it installs on this computer"),
            self.technical(app, receipt),
            tech_toggle,
            faint("Rustyard checks where software comes from, not what it does. Being open source or written in Rust does not make software safe.")
                .size(12.5),
        ]
        .spacing(10);

        column![
            back,
            pixels::dissolve(Ink::for_category(app.manifest.category.as_deref()), seed(app.id())),
            header,
            if stack_columns {
                Element::from(column![replaces, facts].spacing(28))
            } else {
                row![replaces.width(FILL), facts.width(FILL)].spacing(40).into()
            },
            installs,
        ]
        .spacing(28)
        .into()
    }

    pub(super) fn technical<'a>(&'a self, app: &'a App, receipt: Option<&'a Receipt>) -> Element<'a, Message> {
        let mono = |s: String| text(s).size(12.5).font(style::MONO).line_height(1.75);
        let mut c = column![mono(format!("platform:     {}", self.host.platform))];
        match self.plans.get(app.id()) {
            None => c = c.push(muted("Working out how to install on this computer…").size(12.5)),
            Some(Err(e)) => c = c.push(mono(format!("install:      {e}"))),
            Some(Ok(p)) => {
                c = c.push(mono(format!("method:       {}", p.method_label())));
                match &p.action {
                    Action::Download {
                        url, file_name, size, ..
                    } => {
                        c = c.push(mono(format!("asset:        {file_name} ({} bytes)", thousands(*size))));
                        c = c.push(mono(format!("source:       {url}")));
                    }
                    Action::Package { .. } => {
                        c = c.push(mono(format!("command:      {}", p.command().unwrap_or_default())));
                    }
                }
                c = c.push(mono(format!("verification: {}", p.verification.label())));
                for n in &p.notes {
                    c = c.push(mono(format!("note:         {n}")));
                }
            }
        }
        if self.show_tech {
            if let Some(cr) = &app.meta.crate_name {
                c = c.push(mono(format!("crate:        {cr}")));
            }
            if let Some(r) = receipt {
                c = c.push(mono(format!("installed as: {}", r.method.label())));
                c = c.push(mono(format!("verified:     {}", r.verification.label())));
                for f in r.files.iter().chain(&r.executables) {
                    c = c.push(mono(format!("owns:         {}", f.display())));
                }
            }
        }
        container(c).padding([14, 18]).width(FILL).style(style::code).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_counts_on_an_app_page_are_grouped_by_thousands() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(97_106), "97,106");
        assert_eq!(thousands(1_136_026), "1,136,026");
    }

    #[test]
    fn an_app_gets_the_same_art_every_time() {
        assert_eq!(seed("ripgrep"), seed("ripgrep"));
        assert_ne!(seed("ripgrep"), seed("bat"));
    }
}
