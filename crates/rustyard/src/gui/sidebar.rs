use super::*;
use iced::widget::column;

impl Rustyard {
    pub(super) fn sidebar(&self) -> Element<'_, Message> {
        let updates = self.updates().len() + usize::from(self.own_release().is_some());
        let nav = |label: &'static str, page: Page, extra: Option<Element<'static, Message>>| {
            let active = self.page == page && self.detail.is_none();
            // A short orange mark beside the current page; a gap of the
            // same width keeps the labels aligned on the others.
            let mark: Element<'static, Message> = if active {
                container(Space::new()).width(3).height(16).style(style::marker).into()
            } else {
                Space::new().width(3).into()
            };
            let mut r = row![
                mark,
                text(label)
                    .size(14.5)
                    .font(if active { style::SEMIBOLD } else { style::UI })
                    .width(FILL)
            ]
            .spacing(11)
            .height(FILL)
            .align_y(Alignment::Center);
            if let Some(e) = extra {
                r = r.push(e);
            }
            button(r)
                .width(FILL)
                .height(38)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 10.0,
                    bottom: 0.0,
                    left: 7.0,
                })
                .style(style::nav(active))
                .on_press(Message::Nav(page))
        };
        let installed = (!self.receipts.is_empty()).then(|| faint(self.receipts.len().to_string()).size(12.5).into());
        let pending = (updates > 0).then(|| {
            container(text(updates.to_string()).size(11.5).font(style::SEMIBOLD))
                .padding([1, 7])
                .style(style::count)
                .into()
        });
        let brand = row![logo(30.0), text("rustyard").size(24).font(style::SEMIBOLD)]
            .spacing(10)
            .align_y(Alignment::Center);
        let items = container(
            column![
                container(brand).padding(iced::Padding {
                    top: 4.0,
                    right: 6.0,
                    bottom: 22.0,
                    left: 6.0,
                }),
                nav("Discover", Page::Discover, None),
                nav("Installed", Page::Installed, installed),
                nav("Updates", Page::Updates, pending),
                nav("Oxidize", Page::Oxidize, None),
                nav("Settings", Page::Settings, None),
                Space::new().height(FILL),
                button(
                    column![
                        text("Oxidize your app").size(13.5).font(style::SEMIBOLD),
                        muted("Port it to Rust and list it here").size(12.5),
                    ]
                    .spacing(3)
                )
                .width(FILL)
                .padding([12, 12])
                .style(style::promo(self.page == Page::Port && self.detail.is_none()))
                .on_press(Message::Nav(Page::Port)),
                Space::new().height(14),
                container(faint(format!("{} apps · {}", self.index.apps.len(), self.sync_status)).size(12))
                    .padding([0, 6]),
            ]
            .spacing(2),
        )
        .padding(iced::Padding {
            top: 14.0,
            right: 14.0,
            bottom: 18.0,
            left: 14.0,
        })
        .height(FILL);
        container(column![chrome::strip(false), items])
            .width(SIDEBAR)
            .height(FILL)
            .style(style::sidebar)
            .into()
    }
}
