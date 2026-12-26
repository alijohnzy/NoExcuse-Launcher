use crate::app::{LauncherApp, Message};
use crate::i18n::Strings;
use crate::icons;
use crate::theme::ResolvedTheme;
use crate::widgets::{ripple, text};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, Column};
use iced::{Alignment, Element, Length};

pub fn view_folders<'a>(
    app: &'a LauncherApp,
    rt: ResolvedTheme,
    s: &'static Strings,
) -> Element<'a, Message> {
    let add_btn = ripple(
        button(
            row![
                icons::plus(rt.text_primary),
                text(s.folders_add.trim_start_matches("+ "))
                    .size(13)
                    .color(rt.text_primary),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([9, 16])
        .style(move |_, st| rt.secondary_button(st))
        .on_press(Message::PickCustomFolder),
        10.0,
        rt.preset.is_light,
    );

    let is_rtl = app.settings.language.is_rtl();
    let h_align = if is_rtl {
        iced::alignment::Horizontal::Right
    } else {
        iced::alignment::Horizontal::Left
    };
    let title_txt = text(s.folders_title).size(22).color(rt.text_primary);
    let section_header = if is_rtl {
        row![add_btn, horizontal_space(), title_txt]
    } else {
        row![title_txt, horizontal_space(), add_btn]
    }
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let mut list_col = Column::new().spacing(10).width(Length::Fill);
    list_col = list_col.push(
        text(if is_rtl { format!("\u{200F}{}", s.folders_sub) } else { s.folders_sub.to_string() })
            .size(13)
            .color(rt.text_muted)
            .align_x(h_align)
            .width(Length::Fill),
    );

    if app.settings.custom_folders.is_empty() {
        list_col = list_col.push(
            text(if is_rtl { format!("\u{200F}{}", s.folders_empty) } else { s.folders_empty.to_string() })
                .size(13)
                .color(rt.text_muted)
                .align_x(h_align)
                .width(Length::Fill),
        );
    } else {
        for folder in &app.settings.custom_folders {
            let f_rm = folder.clone();
            list_col = list_col.push(
                container(
                    row![
                        icons::folders(rt.accent),
                        text(folder.as_str()).size(13).color(rt.text_primary),
                        horizontal_space(),
                        ripple(
                            button(text(s.folders_remove).size(12).color(rt.danger))
                                .padding([6, 12])
                                .style(move |_, st| rt.secondary_button(st))
                                .on_press(Message::RemoveCustomFolder(f_rm)),
                            8.0,
                            rt.preset.is_light,
                        ),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([10, 14])
                .width(Length::Fill)
                .style(move |_| rt.elevated_card_style()),
            );
        }
    }

    let body = container(list_col)
        .padding(20)
        .width(Length::Fill)
        .style(move |_| rt.card_style());

    scrollable(
        column![section_header, body]
            .spacing(16)
            .padding(iced::Padding {
                top: 6.0,
                right: 22.0,
                bottom: 24.0,
                left: 22.0,
            })
            .width(Length::Fill),
    )
    .style(move |_, st| rt.scrollable_style(st))
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
