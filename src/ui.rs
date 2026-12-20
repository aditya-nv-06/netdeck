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
    let visible_count = app.visible_indices().len();
    let root = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(8),
        Constraint::Length(3),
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
        Span::raw("  Network manager   "),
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
        Span::styled(
            "  VPN ",
            if app.page == Page::Vpn {
                Style::default().fg(Color::Black).bg(Color::Green).bold()
            } else {
                Style::default().fg(Color::Gray)
            },
        ),
        Span::raw(format!(
            "   Devices: {visible_count}   Tab: switch   Wi-Fi {} · Bluetooth {} · Filter {}",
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
                        format!(
                            "    {} {}  ·  {}",
                            if app.page == Page::Wifi {
                                "BSSID"
                            } else {
                                "Address"
                            },
                            n.address,
                            status
                        ),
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
    let kind = match app.page {
        Page::Wifi => "Wi-Fi",
        Page::Bluetooth => "Bluetooth",
        Page::Vpn => "VPN",
    };
    if app.page == Page::Vpn {
        draw_group(
            frame,
            body[0],
            &format!(" VPN profiles · {} ", saved.len()),
            &saved,
        );
    } else {
        draw_group(
            frame,
            left[0],
            &format!(" Saved {kind} · {} ", saved.len()),
            &saved,
        );
        draw_group(
            frame,
            left[1],
            &format!(" Nearby {kind} · {} ", nearby.len()),
            &nearby,
        );
    }
    let details = if let Some(n) = app.selected() {
        let status = if n.active {
            "Connected"
        } else {
            "Disconnected"
        };
        let kind = match app.page {
            Page::Wifi => "Wi-Fi",
            Page::Bluetooth => "Bluetooth",
            Page::Vpn => "VPN",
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
                Span::styled(
                    if app.page == Page::Wifi {
                        "BSSID        "
                    } else {
                        "Address      "
                    },
                    Style::default().fg(Color::DarkGray),
                ),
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
                    Span::styled("Link rate    ", Style::default().fg(Color::DarkGray)),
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
        } else if app.page == Page::Bluetooth {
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
        } else {
            rows.extend([
                Line::from(""),
                Line::from(vec![
                    Span::styled("Profile type ", Style::default().fg(Color::DarkGray)),
                    Span::raw(&n.security),
                ]),
                Line::from("Press c to connect or d to disconnect this VPN."),
            ]);
        }
        rows
    } else {
        vec![
            Line::from(Span::styled(
                match app.page {
                    Page::Vpn => "No saved VPN profiles",
                    _ => "No devices found",
                },
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(match app.page {
                Page::Vpn => "Press r to reload profiles.",
                _ => "Press r to scan again.",
            }),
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
                } else if matches!(app.input_action, Some('c' | 'w' | 'Q')) {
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
                    .title(match app.input_action {
                        Some('Q' | 'c' | 'w' | 'h' | 'P' | 'G') => " Enter password ",
                        Some('O') => " Create hotspot ",
                        Some('V' | 'E') => " Add VPN profile ",
                        Some('s') => " Filter ",
                        _ => " Enter value ",
                    })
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
    if app.help_open {
        let popup = centered(88, 23, area);
        frame.render_widget(Clear, popup);
        let block = Block::default()
            .title(" Shortcut keymap ")
            .borders(Borders::ALL);
        let inner = block.inner(popup);
        frame.render_widget(block, popup);
        let columns = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(inner);
        let section = |title: &str| {
            Line::from(Span::styled(
                title.to_owned(),
                Style::default().fg(Color::Cyan).bold(),
            ))
        };
        let mut navigation = vec![
            section("Navigation"),
            shortcut_line("Tab", "Switch page"),
            shortcut_line("↑ / ↓", "Move selection"),
            shortcut_line("j / k", "Move selection"),
            shortcut_line("PgUp/Dn", "Scroll details"),
            Line::from(""),
            section("Actions"),
            shortcut_line(&app.key_connect.to_string(), "Connect"),
            shortcut_line(&app.key_disconnect.to_string(), "Disconnect"),
            shortcut_line(&app.key_refresh.to_string(), "Refresh / scan"),
            shortcut_line(&app.key_filter.to_string(), "Filter list"),
            shortcut_line(&app.key_sort.to_string(), "Sort list"),
            shortcut_line(&app.key_quit.to_string(), "Quit"),
        ];
        navigation.push(Line::from(""));
        navigation.push(shortcut_line(
            &app.action_keys["history"].to_string(),
            "Action history",
        ));
        navigation.push(shortcut_line(
            &format!("{} / Esc", app.action_keys["help"]),
            "Close help",
        ));
        let device_actions = vec![
            section("Wi-Fi"),
            shortcut_line(&app.action_keys["forget"].to_string(), "Forget profile"),
            shortcut_line(&app.action_keys["rename"].to_string(), "Rename profile"),
            shortcut_line(&app.action_keys["password"].to_string(), "Change password"),
            shortcut_line(
                &app.action_keys["secure_profile"].to_string(),
                "Enable WPA2 security",
            ),
            shortcut_line(
                &app.action_keys["show_password"].to_string(),
                "Show saved password",
            ),
            shortcut_line(
                &app.action_keys["speed_test"].to_string(),
                "Test latency/up/down",
            ),
            shortcut_line(
                &app.action_keys["hotspot"].to_string(),
                "Start/stop hotspot",
            ),
            shortcut_line(
                &app.action_keys["save_profile"].to_string(),
                "Save nearby network",
            ),
            shortcut_line(
                &app.action_keys["hidden"].to_string(),
                "Join hidden network",
            ),
            shortcut_line(
                &format!(
                    "{} / {}",
                    app.action_keys["autoconnect"], app.action_keys["wifi_radio"]
                ),
                "Auto-connect / Wi-Fi",
            ),
            shortcut_line(&app.action_keys["airplane"].to_string(), "Airplane mode"),
            shortcut_line(
                &app.action_keys["copy_address"].to_string(),
                "Copy selected address",
            ),
            section("Bluetooth"),
            shortcut_line(
                &format!("{} / {}", app.action_keys["pair"], app.action_keys["trust"]),
                "Pair / trust",
            ),
            shortcut_line(
                &format!(
                    "{} / {}",
                    app.action_keys["forget"], app.action_keys["bluetooth_scan"]
                ),
                "Unpair / scan",
            ),
            section("VPN"),
            shortcut_line(
                &format!(
                    "{} / {}",
                    app.action_keys["vpn_add"], app.action_keys["forget"]
                ),
                "Add / delete profile",
            ),
            shortcut_line(
                &app.action_keys["vpn_import"].to_string(),
                "Import VPN config",
            ),
            shortcut_line(&app.action_keys["rename"].to_string(), "Rename profile"),
        ];
        frame.render_widget(
            Paragraph::new(navigation).wrap(Wrap { trim: true }),
            columns[0],
        );
        frame.render_widget(
            Paragraph::new(device_actions).wrap(Wrap { trim: true }),
            columns[1],
        );
    }
}

fn footer_lines(app: &App, width: u16) -> Vec<Line<'static>> {
    let mut actions = vec![
        (format!("[{}] Connect", app.key_connect), true),
        (format!("[{}] Disconnect", app.key_disconnect), true),
        (format!("[{}] Scan", app.key_refresh), true),
        (format!("[{}] Filter", app.key_filter), false),
        (format!("[{}] Sort", app.key_sort), false),
        (format!("[{}] Quit", app.key_quit), false),
    ];
    match app.page {
        Page::Wifi => {
            let hotspot_running = app
                .networks
                .iter()
                .any(|network| network.active && network.security == "Hotspot");
            actions.extend([
                (format!("[{}] Forget", app.action_keys["forget"]), false),
                (format!("[{}] Password", app.action_keys["password"]), false),
                (
                    format!("[{}] WPA2", app.action_keys["secure_profile"]),
                    false,
                ),
                (format!("[{}] Speed", app.action_keys["speed_test"]), false),
                (
                    format!(
                        "[{}] {} hotspot",
                        app.action_keys["hotspot"],
                        if hotspot_running { "Stop" } else { "Start" }
                    ),
                    false,
                ),
                (
                    format!("[{}] Copy address", app.action_keys["copy_address"]),
                    false,
                ),
                (format!("[{}] Help", app.action_keys["help"]), false),
            ]);
        }
        Page::Bluetooth => actions.extend([
            (format!("[{}] Pair", app.action_keys["pair"]), false),
            (format!("[{}] Trust", app.action_keys["trust"]), false),
            (format!("[{}] Remove", app.action_keys["forget"]), false),
            (
                format!("[{}] Copy address", app.action_keys["copy_address"]),
                false,
            ),
            (format!("[{}] Help", app.action_keys["help"]), false),
        ]),
        Page::Vpn => actions.extend([
            (format!("[{}] Delete", app.action_keys["forget"]), false),
            (format!("[{}] Add VPN", app.action_keys["vpn_add"]), false),
            (format!("[{}] Import", app.action_keys["vpn_import"]), false),
            (format!("[{}] Rename", app.action_keys["rename"]), false),
            (format!("[{}] Help", app.action_keys["help"]), false),
        ]),
    }
    let max_actions = width.saturating_sub(4) as usize;
    let mut action_bar = String::new();
    for (action, required) in actions {
        let candidate = if action_bar.is_empty() {
            action.clone()
        } else {
            format!("  │  {action}")
        };
        if action_bar.chars().count() + candidate.chars().count() <= max_actions {
            action_bar.push_str(&candidate);
        } else if required {
            continue;
        }
    }
    let max_status = width.saturating_sub(13) as usize;
    let status: String = app.message.chars().take(max_status).collect();
    let status = format!(
        "{status}{}",
        if app.message.chars().count() > max_status {
            "…"
        } else {
            ""
        }
    );
    vec![
        Line::from(Span::styled(action_bar, Style::default().fg(Color::Gray))),
        Line::from(vec![
            Span::styled(
                if app.is_busy() {
                    "RUNNING  "
                } else {
                    "STATUS  "
                },
                Style::default()
                    .fg(if app.is_busy() {
                        Color::Yellow
                    } else {
                        Color::DarkGray
                    })
                    .bold(),
            ),
            Span::styled(
                status,
                if app.monochrome {
                    Style::default().bold()
                } else {
                    Style::default().fg(Color::Cyan)
                },
            ),
        ]),
    ]
}

fn shortcut_line(key: &str, description: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{key:<9}"),
            Style::default().fg(Color::Yellow).bold(),
        ),
        Span::raw(description.to_owned()),
    ])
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
