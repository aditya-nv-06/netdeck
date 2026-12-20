use crate::{
    app::App,
    model::{Network, Page},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

pub fn ui(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let root = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(8),
        Constraint::Length(5),
    ])
    .split(area);
    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            " NETDECK ",
            if app.monochrome {
                Style::default().bold()
            } else {
                Style::default().fg(Color::Black).bg(Color::Cyan).bold()
            },
        ),
        Span::raw("  Network control   "),
        Span::styled(
            " Wi-Fi ",
            if app.page == Page::Wifi {
                Style::default().fg(Color::Black).bg(Color::Green).bold()
            } else {
                Style::default().fg(Color::Gray)
            },
        ),
        Span::styled(
            "  Bluetooth ",
            if app.page == Page::Bluetooth {
                Style::default().fg(Color::Black).bg(Color::Green).bold()
            } else {
                Style::default().fg(Color::Gray)
            },
        ),
        Span::raw(format!(
            "   [Tab] switch   Wi-Fi:{} BT:{}   Filter:{}",
            if app.wifi_radio { "on" } else { "off" },
            if app.bluetooth_radio { "on" } else { "off" },
            if app.filter.is_empty() { "off" } else { "on" }
        )),
    ]))
    .block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(title, root[0]);
    let body =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(root[1]);
    let left =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).split(body[0]);
    let visible = app.visible_indices();
    let saved: Vec<(usize, &Network)> = visible
        .iter()
        .filter_map(|i| app.networks.get(*i).map(|n| (*i, n)))
        .filter(|(_, n)| n.saved || n.active)
        .collect();
    let nearby: Vec<(usize, &Network)> = visible
        .iter()
        .filter_map(|i| app.networks.get(*i).map(|n| (*i, n)))
        .filter(|(_, n)| !n.saved && !n.active)
        .collect();
    let draw_group = |frame: &mut Frame, area: Rect, title: &str, entries: &[(usize, &Network)]| {
        let items: Vec<ListItem> = entries
            .iter()
            .map(|(_, n)| {
                let status = if n.active {
                    "● connected"
                } else if n.saved {
                    "◆ saved"
                } else {
                    "○ available"
                };
                let sig = if app.page == Page::Wifi {
                    format!("{:>3}%", n.signal)
                } else {
                    String::new()
                };
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(
                            format!(" {} ", if n.active { "●" } else { "○" }),
                            Style::default().fg(if n.active {
                                Color::Green
                            } else {
                                Color::DarkGray
                            }),
                        ),
                        Span::styled(&n.name, Style::default().bold()),
                        Span::raw(format!("  {sig}")),
                    ]),
                    Line::from(Span::styled(
                        format!("    {}  ·  {}", n.address, status),
                        Style::default().fg(Color::DarkGray),
                    )),
                ])
            })
            .collect();
        let selected = entries
            .iter()
            .position(|(index, _)| visible.get(app.selected) == Some(index));
        let list = List::new(items)
            .block(Block::default().title(title).borders(Borders::ALL))
            .highlight_style(if app.monochrome {
                Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else {
                Style::default().bg(Color::Rgb(35, 48, 60)).fg(Color::Cyan)
            })
            .highlight_symbol("› ");
        let mut state = ListState::default();
        state.select(selected);
        frame.render_stateful_widget(list, area, &mut state);
    };
    let kind = if app.page == Page::Wifi {
        "Wi-Fi"
    } else {
        "Bluetooth"
    };
    draw_group(
        frame,
        left[0],
        &format!(" Saved / connected {kind} "),
        &saved,
    );
    draw_group(frame, left[1], &format!(" Nearby {kind} "), &nearby);
    let details = if let Some(n) = app.selected() {
        let status = if n.active {
            "Connected"
        } else {
            "Disconnected"
        };
        let kind = if app.page == Page::Wifi {
            "Wi-Fi"
        } else {
            "Bluetooth"
        };
        let mut rows = vec![
            Line::from(Span::styled(
                &n.name,
                Style::default().fg(Color::Cyan).bold(),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("Status       ", Style::default().fg(Color::DarkGray)),
                Span::raw(status),
            ]),
            Line::from(vec![
                Span::styled("Device       ", Style::default().fg(Color::DarkGray)),
                Span::raw(kind),
            ]),
            Line::from(vec![
                Span::styled("Adapter      ", Style::default().fg(Color::DarkGray)),
                Span::raw(if n.adapter.is_empty() {
                    "Automatic"
                } else {
                    &n.adapter
                }),
            ]),
            if app.page == Page::Wifi {
                Line::from(vec![
                    Span::styled("SSID         ", Style::default().fg(Color::DarkGray)),
                    Span::raw(&n.ssid),
                ])
            } else {
                Line::from("")
            },
            Line::from(vec![
                Span::styled("Address      ", Style::default().fg(Color::DarkGray)),
                Span::raw(&n.address),
            ]),
            Line::from(vec![
                Span::styled("Security     ", Style::default().fg(Color::DarkGray)),
                Span::raw(&n.security),
            ]),
            Line::from(vec![
                Span::styled("Saved        ", Style::default().fg(Color::DarkGray)),
                Span::raw(if n.saved { "Yes" } else { "No" }),
            ]),
        ];
        if let Some(profile) = &n.profile {
            rows.push(Line::from(vec![
                Span::styled("Profile      ", Style::default().fg(Color::DarkGray)),
                Span::raw(profile),
            ]));
        }
        if app.page == Page::Wifi {
            let strength = n.signal.parse::<usize>().unwrap_or(0).min(100);
            let filled = strength.div_ceil(10);
            let bars = "█".repeat(filled) + &"░".repeat(10 - filled);
            rows.extend([
                Line::from(vec![
                    Span::styled("Signal       ", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        format!("{}%  {bars}", n.signal),
                        Style::default().fg(if app.monochrome {
                            Color::Gray
                        } else if strength >= 65 {
                            Color::Green
                        } else if strength >= 35 {
                            Color::Yellow
                        } else {
                            Color::Red
                        }),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Channel      ", Style::default().fg(Color::DarkGray)),
                    Span::raw(&n.channel),
                ]),
                Line::from(vec![
                    Span::styled("Rate         ", Style::default().fg(Color::DarkGray)),
                    Span::raw(&n.rate),
                ]),
                Line::from(vec![
                    Span::styled("Frequency    ", Style::default().fg(Color::DarkGray)),
                    Span::raw(&n.frequency),
                ]),
                Line::from(vec![
                    Span::styled("IPv4         ", Style::default().fg(Color::DarkGray)),
                    Span::raw(if n.ipv4.is_empty() { "—" } else { &n.ipv4 }),
                ]),
                Line::from(vec![
                    Span::styled("Gateway      ", Style::default().fg(Color::DarkGray)),
                    Span::raw(if n.gateway.is_empty() {
                        "—"
                    } else {
                        &n.gateway
                    }),
                ]),
                Line::from(vec![
                    Span::styled("DNS          ", Style::default().fg(Color::DarkGray)),
                    Span::raw(if n.dns.is_empty() { "—" } else { &n.dns }),
                ]),
                Line::from(vec![
                    Span::styled("Auto-connect ", Style::default().fg(Color::DarkGray)),
                    Span::raw(if n.autoconnect { "On" } else { "Off" }),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    "Link quality",
                    Style::default().fg(Color::DarkGray),
                )),
                Line::from(Span::styled(
                    format!("{}  {}", "━".repeat(filled), "─".repeat(10 - filled)),
                    Style::default().fg(if app.monochrome {
                        Color::Gray
                    } else if strength >= 65 {
                        Color::Green
                    } else {
                        Color::Yellow
                    }),
                )),
            ]);
        } else {
            let steps = n
                .rssi
                .map(|r| ((r.clamp(-100, -40) + 100) * 10 / 60) as usize)
                .unwrap_or(0);
            let graph = format!("{}{}", "■".repeat(steps), "□".repeat(10 - steps));
            rows.extend([
                Line::from(""),
                Line::from(Span::styled(
                    "Bluetooth link",
                    Style::default().fg(Color::DarkGray),
                )),
                Line::from(vec![
                    Span::styled(
                        graph,
                        Style::default().fg(if app.monochrome {
                            Color::Gray
                        } else if n.active {
                            Color::Green
                        } else {
                            Color::Cyan
                        }),
                    ),
                    Span::raw(
                        n.rssi
                            .map(|r| format!("  {r} dBm"))
                            .unwrap_or_else(|| "  RSSI unavailable".into()),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Battery      ", Style::default().fg(Color::DarkGray)),
                    Span::raw(n.battery.as_deref().unwrap_or("Unavailable")),
                ]),
                Line::from(vec![
                    Span::styled("Trusted      ", Style::default().fg(Color::DarkGray)),
                    Span::raw(if n.trusted { "Yes" } else { "No" }),
                ]),
                Line::from(Span::styled(
                    if n.active {
                        "Connected  ━━━━━━━●"
                    } else if n.saved {
                        "Paired      ━━━━○──"
                    } else {
                        "Discovered  ━━○────"
                    },
                    Style::default().fg(Color::DarkGray),
                )),
            ]);
        }
        rows
    } else {
        vec![
            Line::from(Span::styled(
                "No devices found",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from("Press r to refresh."),
        ]
    };
    frame.render_widget(
        Paragraph::new(details)
            .block(Block::default().title(" Details ").borders(Borders::ALL))
            .wrap(Wrap { trim: true })
            .scroll((app.details_scroll, 0)),
        body[1],
    );
    let footer_lines = footer_lines(app, root[2].width);
    frame.render_widget(
        Paragraph::new(footer_lines)
            .style(if app.monochrome {
                Style::default()
            } else {
                Style::default().fg(Color::Gray)
            })
            .wrap(Wrap { trim: true })
            .block(Block::default().borders(Borders::TOP)),
        root[2],
    );
    if let Some(value) = &app.input {
        let popup = centered(60, 20, area);
        frame.render_widget(Clear, popup);
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    &app.input_title,
                    Style::default().fg(Color::Cyan).bold(),
                )),
                Line::from(""),
                Line::from(if app.input_action == Some('s') {
                    format!("Filter: {value}▌")
                } else if app.input_action == Some('c') || app.input_action == Some('w') {
                    format!("Input: {}▌", "•".repeat(value.len()))
                } else {
                    format!("Input: {value}▌")
                }),
                Line::from(""),
                Line::from(Span::styled(
                    "Enter accept   Esc cancel",
                    Style::default().fg(Color::DarkGray),
                )),
            ])
            .block(
                Block::default()
                    .title(" Secure connection ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Cyan)),
            ),
            popup,
        );
    }
    if let Some((text, _)) = &app.confirm {
        let popup = centered(56, 9, area);
        frame.render_widget(Clear, popup);
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(text.as_str()),
                Line::from(""),
                Line::from("y / Enter confirm     n / Esc cancel"),
            ])
            .block(
                Block::default()
                    .title(" Confirm action ")
                    .borders(Borders::ALL),
            ),
            popup,
        );
    }
    if app.history_open {
        let popup = centered(88, 18, area);
        frame.render_widget(Clear, popup);
        let mut rows = vec![
            Line::from(Span::styled(
                "Recent actions and errors (session only)",
                Style::default().fg(Color::Cyan).bold(),
            )),
            Line::from(""),
        ];
        let count = app.history.len().min(12);
        if count == 0 {
            rows.push(Line::from("No actions recorded yet."));
        }
        for entry in app.history.iter().rev().take(12).rev() {
            rows.push(Line::from(entry.as_str()));
        }
        rows.push(Line::from(""));
        rows.push(Line::from("Press H or Esc to close"));
        frame.render_widget(
            Paragraph::new(rows)
                .block(
                    Block::default()
                        .title(" Connection history ")
                        .borders(Borders::ALL),
                )
                .wrap(Wrap { trim: true }),
            popup,
        );
    }
}

fn footer_lines(app: &App, width: u16) -> Vec<Line<'static>> {
    let common = format!(
        "{} connect · {} disconnect",
        app.key_connect, app.key_disconnect
    );
    let scan_filter = format!(
        "{} scan · {} filter · {} sort · {} quit",
        app.key_refresh, app.key_filter, app.key_sort, app.key_quit
    );
    let specific = match app.page {
        Page::Wifi => {
            "f forget · n rename · w password · a auto · W radio · A airplane · h hidden · H history"
        }
        Page::Bluetooth => {
            if app.bluetooth_scanning {
                "S stop scan · p pair · t trust · f remove · B radio · A plane · H history"
            } else {
                "S scan on · p pair · t trust · f remove · B radio · A plane · H history"
            }
        }
    };
    let mut lines = if width >= 100 {
        vec![
            Line::from("↑↓ move · PgUp/PgDn details · ".to_owned() + &common),
            Line::from(scan_filter),
            Line::from(specific),
        ]
    } else if width >= 70 {
        let compact_specific = match app.page {
            Page::Wifi => "f forget · n rename · w pass · a auto · W radio · A plane",
            Page::Bluetooth => "S scan · p pair · t trust · f remove · B radio · A plane",
        };
        vec![
            Line::from("↑↓ move · ".to_owned() + &common),
            Line::from(scan_filter),
            Line::from(compact_specific),
        ]
    } else if width >= 50 {
        let device_actions = match app.page {
            Page::Wifi => "n rename · w pass · a auto · W radio · A plane",
            Page::Bluetooth => "S scan · p pair · t trust · B radio · A plane",
        };
        vec![
            Line::from(format!(
                "↑↓ move · {} connect · {} disconnect · {} scan",
                app.key_connect, app.key_disconnect, app.key_refresh
            )),
            Line::from(format!(
                "{} filter · {} sort · {} quit · f forget",
                app.key_filter, app.key_sort, app.key_quit
            )),
            Line::from(device_actions),
        ]
    } else {
        let compact = match app.page {
            Page::Wifi => "f forget · W radio · A plane",
            Page::Bluetooth => "S scan · p pair · t trust",
        };
        vec![
            Line::from("↑↓ move · c connect · d disconnect"),
            Line::from("r scan · / filter · q quit"),
            Line::from(compact),
        ]
    };
    let max_status = width.saturating_sub(5) as usize;
    let status: String = app.message.chars().take(max_status).collect();
    lines.push(Line::from(Span::styled(
        format!(
            "{status}{}",
            if app.message.chars().count() > max_status {
                "…"
            } else {
                ""
            }
        ),
        if app.monochrome {
            Style::default().bold()
        } else {
            Style::default().fg(Color::Cyan)
        },
    )));
    lines
}

fn centered(w: u16, h: u16, r: Rect) -> Rect {
    let width = w.min(r.width.saturating_sub(2));
    let height = h.min(r.height.saturating_sub(2));
    Rect::new(
        r.x + (r.width - width) / 2,
        r.y + (r.height - height) / 2,
        width,
        height,
    )
}
