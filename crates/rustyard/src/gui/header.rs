use super::*;
use iced::widget::{center, column};

/// How tall the header's own row is, under the window's title strip.
const BAR: f32 = 52.0;

/// What the theme switch picks: the other theme, and back to following the
/// system when that is what the system shows, as on the website.
fn switch_to(dark: bool, system_dark: Option<bool>) -> ThemeChoice {
    match system_dark {
        Some(system) if system != dark => ThemeChoice::System,
        _ if dark => ThemeChoice::Light,
        _ => ThemeChoice::Dark,
    }
}

impl Rustyard {
    /// The website's top bar: the logo, the pages, the theme switch, Star
    /// and the call to oxidize an app, on the warm ground that fades into
    /// the page. The whole bar moves the window.
    pub(super) fn header(&self) -> Element<'_, Message> {
        let updates = self.updates().len() + usize::from(self.own_release().is_some());
        let roomy = self.width >= 940.0;
        let link = |label: &'static str, page: Page, extra: Option<Element<'static, Message>>| {
            let active = self.page == page && self.detail.is_none();
            let mut words = row![text(label).size(15)].spacing(7).align_y(Alignment::Center);
            if let Some(e) = extra {
                words = words.push(e);
            }
            let mark: Element<'static, Message> = if active {
                container(Space::new())
                    .width(FILL)
                    .height(2)
                    .style(style::underline)
                    .into()
            } else {
                Space::new().height(2).into()
            };
            button(
                column![Space::new().height(2), words, mark]
                    .spacing(5)
                    .width(Length::Shrink),
            )
            .height(36)
            .padding([0, if roomy { 13 } else { 9 }])
            .style(style::nav_link(active))
            .on_press(Message::Nav(page))
        };
        let installed = (!self.receipts.is_empty()).then(|| faint(self.receipts.len().to_string()).size(13).into());
        let pending = (updates > 0).then(|| {
            container(text(updates.to_string()).size(11.5).font(style::SEMIBOLD))
                .padding([1, 7])
                .style(style::count)
                .into()
        });
        let brand = button(
            row![logo(30.0), text("rustyard").size(22).font(style::SEMIBOLD)]
                .spacing(9)
                .align_y(Alignment::Center),
        )
        .padding([2, 4])
        .style(style::nav_link(true))
        .on_press(Message::Nav(Page::Discover));

        let dark = self.dark().unwrap_or(false);
        let next = switch_to(dark, self.system_dark);
        let switch = tooltip(
            button(center(pixels::glyph(
                if dark { pixels::SUN } else { pixels::MOON },
                2.0,
            )))
            .width(36)
            .height(36)
            .padding(0)
            .style(style::nav_link(false))
            .on_press(Message::SetTheme(next)),
            container(text(if dark { "Light mode" } else { "Dark mode" }).size(12))
                .padding([7, 10])
                .style(style::hint),
            tooltip::Position::Bottom,
        )
        .gap(6);

        let mut bar = row![
            brand,
            Space::new().width(FILL),
            link("Discover", Page::Discover, None),
            link("Installed", Page::Installed, installed),
            link("Updates", Page::Updates, pending),
            link("Oxidize", Page::Oxidize, None),
            link("Settings", Page::Settings, None),
            switch,
        ]
        .spacing(4)
        .align_y(Alignment::Center);
        if self.width >= 1040.0 {
            bar = bar.push(
                button(
                    row![text("★").size(14).color(style::ORANGE), text("Star").size(14)]
                        .spacing(6)
                        .height(FILL)
                        .align_y(Alignment::Center),
                )
                .height(36)
                .padding([0, 14])
                .style(style::round(style::secondary))
                .on_press(Message::Url(REPO.to_string())),
            );
        }
        bar = bar.push(
            button(
                text("Oxidize your app")
                    .size(14)
                    .font(style::MEDIUM)
                    .height(FILL)
                    .align_y(Alignment::Center),
            )
            .height(36)
            .padding([0, 16])
            .style(style::round(style::primary))
            .on_press(Message::Nav(Page::Port)),
        );
        let bar = container(container(bar).max_width(PAGE_WIDTH))
            .height(BAR)
            .padding([0, PAGE_MARGIN as u16 - 4])
            .center_x(FILL)
            .center_y(BAR);
        let height = chrome::TITLE_BAR_HEIGHT + BAR;
        let drag = mouse_area(container(Space::new()).width(FILL).height(height))
            .on_press(chrome::Op::Drag.into())
            .on_double_click(chrome::Op::Maximize.into());
        container(stack![drag, column![chrome::strip(true), bar]])
            .width(FILL)
            .height(height)
            .style(style::header)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_picks_the_other_theme_and_follows_the_system_back() {
        assert_eq!(switch_to(true, Some(true)), ThemeChoice::Light);
        assert_eq!(switch_to(false, Some(true)), ThemeChoice::System);
        assert_eq!(switch_to(false, Some(false)), ThemeChoice::Dark);
        assert_eq!(switch_to(true, Some(false)), ThemeChoice::System);
        assert_eq!(switch_to(false, None), ThemeChoice::Dark);
    }
}
