//! The dashboard: a Windows 95 window drawn in your terminal, with a
//! defrag-style memory map, gauges that lie, and a Turbo Compress button
//! that makes everything worse.

use crate::ballast::{Ballast, MIB};
use crate::spec;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Gauge, Paragraph, Sparkline};
use ratatui::{DefaultTerminal, Frame};
use std::io;
use std::time::{Duration, Instant};
use sysinfo::System;

// The Windows 95 palette.
const TEAL: Color = Color::Rgb(0, 128, 128);
const GRAY: Color = Color::Rgb(192, 192, 192);
const SHADOW: Color = Color::Rgb(128, 128, 128);
const NAVY: Color = Color::Rgb(0, 0, 128);
const BSOD: Color = Color::Rgb(0, 0, 170);

const MIN_W: u16 = 80;
const MIN_H: u16 = 30;
const TURBO_SECS: f64 = 3.0;
const HISTORY: usize = 256;

/// Boltzmann constant, J/K. For the thermodynamics panel.
const K_B: f64 = 1.380_649e-23;
const ROOM_TEMP_K: f64 = 300.0;

const TURBO_STAGES: &[&str] = &[
    "Defragmenting the defragmenter",
    "Applying turbo to the turbo",
    "Compressing the compression algorithm",
    "Downloading more RAM",
    "Aligning bits to the magnetic north",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Free,
    Compressed,
    Quantum,
    Doubling,
    Placebo,
}

impl Cell {
    fn style(self) -> (char, Color) {
        match self {
            Cell::Free => ('░', SHADOW),
            Cell::Compressed => ('█', NAVY),
            Cell::Quantum => ('█', Color::Rgb(0, 170, 170)),
            Cell::Doubling => ('█', Color::Rgb(200, 170, 0)),
            Cell::Placebo => ('█', Color::Rgb(190, 0, 0)),
        }
    }
}

enum Dialog {
    None,
    Turbo { started: Instant },
    Message { title: &'static str, lines: Vec<String> },
    About,
    ConfirmQuit,
    Bsod,
}

struct App {
    sys: System,
    ballast: Ballast,
    total_mb: u64,
    used_mb: u64,
    available_mb: u64,
    turbo_level: u32,
    saved_mb: u64,
    ratio_hundredths: u64,
    ratio_history: Vec<u64>,
    pages_compressed: u64,
    log: Vec<(Duration, String)>,
    cells: Vec<Cell>,
    map_width: usize,
    head: usize,
    started: Instant,
    tick: u32,
    dialog: Dialog,
    quit: bool,
}

pub fn run(sys: System, ballast: Ballast) -> io::Result<()> {
    let mut app = App::new(sys, ballast);
    ratatui::run(|terminal| app.run(terminal))
}

impl App {
    fn new(mut sys: System, ballast: Ballast) -> Self {
        sys.refresh_memory();
        let mut app = App {
            total_mb: sys.total_memory() / MIB,
            used_mb: sys.used_memory() / MIB,
            available_mb: sys.available_memory() / MIB,
            sys,
            ballast,
            turbo_level: 0,
            saved_mb: 0,
            ratio_hundredths: 200,
            ratio_history: Vec::with_capacity(HISTORY),
            pages_compressed: 0,
            log: Vec::new(),
            cells: Vec::new(),
            map_width: 0,
            head: 0,
            started: Instant::now(),
            tick: 0,
            dialog: Dialog::None,
            quit: false,
        };
        let mb = app.ballast.mb();
        app.log(format!("Allocated {mb} MB of proprietary placebo buffer"));
        app.log("SoftRAM engaged. Your RAM is now doubled.".into());
        app
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let tick = Duration::from_millis(spec::TICK_MS.into());
        let mut next_tick = Instant::now();
        while !self.quit {
            terminal.draw(|f| self.draw(f))?;
            let timeout = next_tick.saturating_duration_since(Instant::now());
            if event::poll(timeout)?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                self.on_key(key);
            }
            if Instant::now() >= next_tick {
                self.on_tick();
                next_tick += tick;
            }
        }
        Ok(())
    }

    /// The claimed multiplier: 2x, and Turbo doubles it again each time.
    fn multiplier(&self) -> u64 {
        2u64 << self.turbo_level.min(40)
    }

    fn log(&mut self, msg: String) {
        self.log.push((self.started.elapsed(), msg));
        if self.log.len() > 100 {
            self.log.remove(0);
        }
    }

    fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        match self.dialog {
            Dialog::None => match key.code {
                KeyCode::Char('t' | 'T') => {
                    self.dialog = Dialog::Turbo { started: Instant::now() };
                    self.log("TURBO COMPRESS engaged. Hold on to your bits.".into());
                }
                KeyCode::Char('a' | 'A') | KeyCode::F(1) => self.dialog = Dialog::About,
                KeyCode::Char('b' | 'B') => self.dialog = Dialog::Bsod,
                KeyCode::Char('q' | 'Q') | KeyCode::Esc => self.dialog = Dialog::ConfirmQuit,
                _ => {}
            },
            Dialog::Turbo { .. } => {} // You cannot stop Turbo. Nobody can.
            Dialog::ConfirmQuit => match key.code {
                KeyCode::Char('y' | 'Y') => self.quit = true,
                KeyCode::Char('n' | 'N') | KeyCode::Esc => {
                    self.dialog = Dialog::None;
                    self.log("Halving cancelled. Your RAM stays doubled.".into());
                }
                _ => {}
            },
            Dialog::Bsod | Dialog::About | Dialog::Message { .. } => {
                self.dialog = Dialog::None;
            }
        }
    }

    fn on_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        self.sys.refresh_memory();
        self.used_mb = self.sys.used_memory() / MIB;
        self.available_mb = self.sys.available_memory() / MIB;

        let (s_lo, s_hi) = spec::SAVED_FACTOR_HUNDREDTHS;
        let (r_lo, r_hi) = spec::RATIO_HUNDREDTHS;
        let boost = self.multiplier() / 2;
        self.saved_mb = self.used_mb * u64::from(rand::random_range(s_lo..=s_hi)) / 100 * boost;
        self.ratio_hundredths = u64::from(rand::random_range(r_lo..=r_hi)) * boost;
        if self.ratio_history.len() == HISTORY {
            self.ratio_history.remove(0);
        }
        self.ratio_history.push(self.ratio_hundredths);
        self.pages_compressed += rand::random_range(1_000..5_000) * boost;

        if self.tick.is_multiple_of(spec::LOG_EVERY_TICKS) {
            let msg = spec::FAKE_LOG[rand::random_range(0..spec::FAKE_LOG.len())];
            self.log(format!("{msg}..."));
        }

        self.step_map();

        if let Dialog::Turbo { started } = self.dialog
            && started.elapsed().as_secs_f64() >= TURBO_SECS
        {
            self.finish_turbo();
        }
    }

    fn finish_turbo(&mut self) {
        // Turbo really does waste more RAM, but never more than half of
        // what is still free.
        let ok = spec::TURBO_MB <= self.available_mb / 2 && self.ballast.grow(spec::TURBO_MB).is_ok();
        if ok {
            self.turbo_level += 1;
            let effective = self.total_mb * self.multiplier();
            self.log(format!("Turbo level {} reached. Freed -{} MB.", self.turbo_level, spec::TURBO_MB));
            self.dialog = Dialog::Message {
                title: "Turbo Compress",
                lines: vec![
                    "Turbo Compress completed successfully!".into(),
                    String::new(),
                    format!("RAM freed:         -{} MB", spec::TURBO_MB),
                    format!("Effective RAM:     {effective} MB ({}x)", self.multiplier()),
                    format!("Placebo buffer:    {} MB", self.ballast.mb()),
                    String::new(),
                    "Your computer is now measurably slower,".into(),
                    "which proves it is working harder.".into(),
                ],
            };
        } else {
            self.log("Turbo failed: out of RAM to waste.".into());
            self.dialog = Dialog::Message {
                title: "SoftRAM 95",
                lines: vec![
                    "Turbo Compress could not continue.".into(),
                    String::new(),
                    "There is not enough free RAM left to waste.".into(),
                    "Please download more RAM and try again.".into(),
                ],
            };
        }
    }

    // ---- Defrag-style memory map -------------------------------------

    fn placebo_fraction(&self) -> f64 {
        self.ballast.mb() as f64 / self.total_mb.max(1) as f64
    }

    fn used_fraction(&self) -> f64 {
        self.used_mb as f64 / self.total_mb.max(1) as f64
    }

    /// Lays the map out again when the terminal is resized.
    fn ensure_map(&mut self, width: usize, height: usize) {
        let n = width * height;
        if n == self.cells.len() && width == self.map_width {
            return;
        }
        let used = self.used_fraction();
        self.map_width = width;
        self.head = 0;
        self.cells = (0..n)
            .map(|_| if rand::random_bool(used.clamp(0.0, 1.0)) { Cell::Compressed } else { Cell::Free })
            .collect();
        self.top_up_placebo();
    }

    /// Placebo cells match the real buffer's share of RAM, at least one,
    /// because the placebo is the only real thing on the map.
    fn top_up_placebo(&mut self) {
        let n = self.cells.len();
        if n == 0 {
            return;
        }
        let want = ((self.placebo_fraction() * n as f64).ceil() as usize).clamp(1, n);
        let mut have = self.cells.iter().filter(|&&c| c == Cell::Placebo).count();
        while have < want {
            let i = rand::random_range(0..n);
            if self.cells[i] != Cell::Placebo {
                self.cells[i] = Cell::Placebo;
                have += 1;
            }
        }
    }

    fn step_map(&mut self) {
        let n = self.cells.len();
        if n == 0 {
            return;
        }
        let step = (self.map_width / 2).max(1);
        let used = self.used_fraction().clamp(0.0, 1.0);

        // The cells the "doubling head" just left settle down.
        for i in 0..n {
            if self.cells[i] == Cell::Doubling {
                self.cells[i] = if rand::random_bool(used) { Cell::Compressed } else { Cell::Free };
            }
        }
        // The head moves on, like a defragmenter, but with less purpose.
        for k in 0..step {
            let i = (self.head + k) % n;
            if self.cells[i] != Cell::Placebo {
                self.cells[i] = Cell::Doubling;
            }
        }
        self.head = (self.head + step) % n;

        // Quantum pages: compressed and not compressed until observed.
        for _ in 0..(n / 40).max(1) {
            let i = rand::random_range(0..n);
            self.cells[i] = match self.cells[i] {
                Cell::Compressed => Cell::Quantum,
                Cell::Quantum => Cell::Compressed,
                c => c,
            };
        }
        self.top_up_placebo();
    }

    // ---- Drawing -------------------------------------------------------

    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        f.render_widget(Block::default().style(Style::new().bg(TEAL)), area);

        if area.width < MIN_W || area.height < MIN_H {
            let msg = Paragraph::new(vec![
                Line::from("Your terminal is too small."),
                Line::from("Try running SoftRAM on it first."),
                Line::from(format!("(need {MIN_W}x{MIN_H}, have {}x{})", area.width, area.height)),
            ])
            .alignment(Alignment::Center)
            .style(Style::new().fg(Color::White).bg(TEAL));
            f.render_widget(msg, area);
            return;
        }

        if let Dialog::Bsod = self.dialog {
            draw_bsod(f, area);
            return;
        }

        let win = Rect::new(area.x + 2, area.y + 1, area.width - 4, area.height - 2);
        // Drop shadow, then the window.
        f.render_widget(
            Block::default().style(Style::new().bg(Color::Black)),
            Rect::new(win.x + 1, win.y + 1, win.width, win.height),
        );
        let title = format!("SoftRAM 95 - Now Doubling ({}x)", self.multiplier());
        let inner = window_frame(f, win, &title);

        let [menu, gauges, middle, spark, log, buttons, status] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(4),
            Constraint::Min(8),
            Constraint::Length(4),
            Constraint::Length(6),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);

        draw_menu(f, menu);
        self.draw_gauges(f, gauges);
        let [map, stats] = Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(middle);
        self.draw_map(f, map);
        self.draw_stats(f, stats);
        self.draw_sparkline(f, spark);
        self.draw_log(f, log);
        draw_buttons(f, buttons);
        self.draw_status(f, status);

        match &self.dialog {
            Dialog::None | Dialog::Bsod => {}
            Dialog::Turbo { started } => draw_turbo(f, area, started.elapsed().as_secs_f64() / TURBO_SECS),
            Dialog::Message { title, lines } => draw_message(f, area, title, lines, "[ OK ]"),
            Dialog::About => draw_message(f, area, "About SoftRAM-rs", &about_lines(), "[ OK ]"),
            Dialog::ConfirmQuit => draw_message(
                f,
                area,
                "Exit SoftRAM",
                &[
                    "Exiting SoftRAM will halve your RAM.".into(),
                    "Your programs may become 50% smaller.".into(),
                    String::new(),
                    "Really halve your RAM?".into(),
                ],
                "[ Yes (Y) ]   [ No (N) ]",
            ),
        }
    }

    fn draw_gauges(&self, f: &mut Frame, area: Rect) {
        let rows = Layout::vertical([Constraint::Length(1); 4]).split(area);
        let real = self.used_mb as f64 / self.total_mb.max(1) as f64;
        let virt_total = self.total_mb * self.multiplier();
        let virt = self.used_mb as f64 / virt_total.max(1) as f64;
        let placebo = self.placebo_fraction();

        gauge_row(f, rows[0], "Physical RAM (boring)", real, format!("{} / {} MB", self.used_mb, self.total_mb));
        gauge_row(
            f,
            rows[1],
            "SoftRAM RAM (exciting)",
            virt,
            format!("{} / {virt_total} MB, {:.0}% free-er", self.used_mb, (1.0 - virt) * 100.0),
        );
        gauge_row(f, rows[2], "Placebo buffer (real!)", placebo, format!("{} MB", self.ballast.mb()));
        let ratio = format!("{}.{:02}:1", self.ratio_hundredths / 100, self.ratio_hundredths % 100);
        let line = Line::from(vec![
            Span::raw(format!("{:<24}", " Compression ratio")),
            Span::styled(ratio, Style::new().add_modifier(Modifier::BOLD)),
            Span::raw(format!("   \"Saved\": {} MB", self.saved_mb)),
        ]);
        f.render_widget(Paragraph::new(line), rows[3]);
    }

    fn draw_map(&mut self, f: &mut Frame, area: Rect) {
        let block = sunken_block(" Memory Map ");
        let inner = block.inner(area);
        f.render_widget(block, area);
        let [grid, legend] = Layout::vertical([Constraint::Min(1), Constraint::Length(3)]).areas(inner);

        // Each cell is drawn as a glyph plus a gap, the look of a defrag map.
        let width = (grid.width / 2) as usize;
        self.ensure_map(width, grid.height as usize);
        let lines: Vec<Line> = self
            .cells
            .chunks(width.max(1))
            .map(|row| {
                Line::from(
                    row.iter()
                        .map(|c| {
                            let (glyph, color) = c.style();
                            Span::styled(format!("{glyph} "), Style::new().fg(color))
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        f.render_widget(Paragraph::new(lines).style(Style::new().bg(Color::White)), grid);

        let key = |cell: Cell, label: &'static str| {
            let (glyph, color) = cell.style();
            vec![Span::styled(format!(" {glyph} "), Style::new().fg(color)), Span::raw(label)]
        };
        let legend_lines = vec![
            Line::from([key(Cell::Compressed, "Compressed  "), key(Cell::Quantum, "Superposition")].concat()),
            Line::from([key(Cell::Doubling, "Doubling    "), key(Cell::Free, "Free (wasted)")].concat()),
            Line::from(key(Cell::Placebo, "Placebo (the only real thing here)")),
        ];
        f.render_widget(Paragraph::new(legend_lines), legend);
    }

    fn draw_stats(&self, f: &mut Frame, area: Rect) {
        let block = sunken_block(" Advanced Statistics ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        // Bits "saved" and what the physics would say about deleting them.
        let bits = self.saved_mb as f64 * MIB as f64 * 8.0;
        let entropy = bits * K_B * std::f64::consts::LN_2;
        let landauer = entropy * ROOM_TEMP_K;
        let up = self.started.elapsed().as_secs();

        let row = |k: &str, v: String| Line::from(vec![Span::raw(format!(" {k:<19}")), Span::styled(v, Style::new().fg(NAVY))]);
        let lines = vec![
            row("Pages compressed", format!("{}", self.pages_compressed)),
            row("Pages decompressed", "0 (why would we?)".into()),
            row("Entropy reversed", format!("{entropy:.3e} J/K")),
            row("Landauer heat owed", format!("{landauer:.3e} J @300K")),
            row("Weissman score", format!("{:.1}", 2.6 * self.multiplier() as f64)),
            row("Unsafe blocks", "0 (checked twice)".into()),
            row("Borrow checker", "content".into()),
            row("Mean time btw 2x", format!("{} ms", spec::TICK_MS)),
            row("Uptime", format!("{:02}:{:02}:{:02}", up / 3600, up / 60 % 60, up % 60)),
            row("Turbo level", format!("{}", self.turbo_level)),
        ];
        f.render_widget(Paragraph::new(lines), inner);
    }

    fn draw_sparkline(&self, f: &mut Frame, area: Rect) {
        let block = sunken_block(" Compression Ratio History (higher is better, all of it is fake) ");
        let inner = block.inner(area);
        f.render_widget(block, area);
        let w = inner.width as usize;
        let data = &self.ratio_history[self.ratio_history.len().saturating_sub(w)..];
        f.render_widget(Sparkline::default().data(data).style(Style::new().fg(NAVY).bg(Color::White)), inner);
    }

    fn draw_log(&self, f: &mut Frame, area: Rect) {
        let block = sunken_block(" Activity Log ");
        let inner = block.inner(area);
        f.render_widget(block, area);
        let h = inner.height as usize;
        let lines: Vec<Line> = self.log[self.log.len().saturating_sub(h)..]
            .iter()
            .map(|(t, msg)| {
                let ms = t.as_millis();
                Line::from(vec![
                    Span::styled(
                        format!(" [{:02}:{:02}.{:03}] ", ms / 60_000, ms / 1000 % 60, ms % 1000),
                        Style::new().fg(SHADOW),
                    ),
                    Span::raw(msg.clone()),
                ])
            })
            .collect();
        f.render_widget(Paragraph::new(lines).style(Style::new().bg(Color::White)), inner);
    }

    fn draw_status(&self, f: &mut Frame, area: Rect) {
        let spin = spec::SPINNER[self.tick as usize % spec::SPINNER.len()];
        let text = format!(
            " {spin} Ready | 100% Rust, 0% compression | Doubled: Yes | Lies told: {} ",
            self.tick
        );
        f.render_widget(Paragraph::new(text).style(Style::new().fg(Color::Black).bg(GRAY)), area);
    }
}

// ---- Win95 chrome --------------------------------------------------------

/// Draws a window with a navy title bar and returns its client area.
fn window_frame(f: &mut Frame, area: Rect, title: &str) -> Rect {
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::White).bg(GRAY))
        .style(Style::new().fg(Color::Black).bg(GRAY));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let [bar, client] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
    let buttons = "[_][□][X]";
    let pad = (bar.width as usize).saturating_sub(title.chars().count() + buttons.chars().count() + 3);
    let line = format!(" ▣ {title}{}{buttons}", " ".repeat(pad));
    f.render_widget(
        Paragraph::new(line).style(Style::new().fg(Color::White).bg(NAVY).add_modifier(Modifier::BOLD)),
        bar,
    );
    client
}

fn sunken_block(title: &'static str) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(SHADOW))
        .title(title)
        .title_style(Style::new().fg(Color::Black))
}

fn underline_first(label: &str) -> Vec<Span<'static>> {
    let mut chars = label.chars();
    let first = chars.next().map(String::from).unwrap_or_default();
    vec![
        Span::styled(first, Style::new().add_modifier(Modifier::UNDERLINED)),
        Span::raw(chars.collect::<String>()),
    ]
}

fn draw_menu(f: &mut Frame, area: Rect) {
    let mut spans = vec![Span::raw(" ")];
    for item in ["File", "Edit", "View", "Compress", "Quantum", "Help"] {
        spans.extend(underline_first(item));
        spans.push(Span::raw("  "));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn draw_buttons(f: &mut Frame, area: Rect) {
    let mut spans = vec![Span::raw(" ")];
    for label in ["Turbo Compress", "About", "BSOD", "Quit"] {
        spans.push(Span::styled("[ ", Style::new().fg(SHADOW)));
        spans.extend(underline_first(label));
        spans.push(Span::styled(" ]", Style::new().fg(SHADOW)));
        spans.push(Span::raw("  "));
    }
    f.render_widget(Paragraph::new(Line::from(spans)).alignment(Alignment::Center), area);
}

fn gauge_row(f: &mut Frame, area: Rect, label: &str, ratio: f64, text: String) {
    let [l, g] = Layout::horizontal([Constraint::Length(24), Constraint::Min(10)]).areas(area);
    f.render_widget(Paragraph::new(format!(" {label}")), l);
    f.render_widget(
        Gauge::default()
            .ratio(ratio.clamp(0.0, 1.0))
            .label(text)
            .gauge_style(Style::new().fg(NAVY).bg(Color::White)),
        g,
    );
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h)
}

fn draw_message(f: &mut Frame, area: Rect, title: &str, lines: &[String], buttons: &str) {
    let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(buttons.len()) as u16 + 8;
    let h = lines.len() as u16 + 6;
    let rect = centered(area, w, h);
    let inner = window_frame(f, rect, title);
    let [body, btn] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
    let text: Vec<Line> = std::iter::once(Line::raw(""))
        .chain(lines.iter().map(|l| Line::raw(format!("  {l}"))))
        .collect();
    f.render_widget(Paragraph::new(text), body);
    f.render_widget(Paragraph::new(buttons.to_string()).alignment(Alignment::Center), btn);
}

fn draw_turbo(f: &mut Frame, area: Rect, progress: f64) {
    let rect = centered(area, 56, 9);
    let inner = window_frame(f, rect, "Turbo Compress");
    let [_, msg, _, bar, _] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);
    let stage = TURBO_STAGES[((progress * TURBO_STAGES.len() as f64) as usize).min(TURBO_STAGES.len() - 1)];
    f.render_widget(Paragraph::new(format!("  {stage}...")), msg);
    let bar = Rect::new(bar.x + 2, bar.y, bar.width.saturating_sub(4), 1);
    f.render_widget(
        Gauge::default()
            .ratio(progress.clamp(0.0, 1.0))
            .use_unicode(true)
            .gauge_style(Style::new().fg(NAVY).bg(Color::White)),
        bar,
    );
}

fn draw_bsod(f: &mut Frame, area: Rect) {
    let style = Style::new().fg(Color::White).bg(BSOD);
    f.render_widget(Block::default().style(style), area);
    let lines = vec![
        Line::from(Span::styled(" SoftRAM ", Style::new().fg(BSOD).bg(GRAY))).centered(),
        Line::raw(""),
        Line::raw("A fatal exception 0E has occurred at 0028:C0FFEE95 in VXD SOFTRAM(01) +"),
        Line::raw("00000042. The current application will be terminated."),
        Line::raw(""),
        Line::raw("*  Press any key to terminate the current application."),
        Line::raw("*  Press CTRL+ALT+DEL to restart your computer. You will"),
        Line::raw("   lose any unsaved information in all applications."),
        Line::raw(""),
        Line::raw("Just kidding. SoftRAM-rs is memory-safe. It cannot crash."),
        Line::raw("It also cannot compress."),
        Line::raw(""),
        Line::raw("Press any key to continue _").centered(),
    ];
    let rect = centered(area, 76, lines.len() as u16);
    f.render_widget(Paragraph::new(lines).style(style), rect);
}

fn about_lines() -> Vec<String> {
    let major: u32 = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap_or(95);
    vec![
        r"      _~^~^~_          SoftRAM-rs".into(),
        format!(r"  \) /  o o  \ (/      Version {} (doubled: {}.0)", spec::VERSION, major * 2),
        r"    '_   -   _'        ".into(),
        r"    / '-----' \        Patent pending: Method for".into(),
        r"                       Doubling RAM by Believing".into(),
        String::new(),
        format!("Running on {} / {}", std::env::consts::OS, std::env::consts::ARCH),
        "Licensed under the WTFPL and the Second Law".into(),
        "of Thermodynamics (appeal pending).".into(),
        String::new(),
        "No pages were harmed in the making of this".into(),
        "software, because no pages were touched.".into(),
        "(Except the placebo ones. Those, we touched.)".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn app() -> App {
        let mut ballast = Ballast::default();
        ballast.grow(1).unwrap();
        App::new(System::new().unwrap(), ballast)
    }

    fn render(app: &mut App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| app.draw(f)).unwrap();
        let buf = term.backend().buffer();
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>().trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn dashboard_renders() {
        let mut app = app();
        render(&mut app, 100, 36); // first draw lays out the memory map
        for _ in 0..spec::LOG_EVERY_TICKS {
            app.on_tick();
        }
        let screen = render(&mut app, 100, 36);
        println!("{screen}");
        for needle in ["SoftRAM 95 - Now Doubling (2x)", "Memory Map", "Placebo", "Turbo Compress", "Activity Log"] {
            assert!(screen.contains(needle), "missing {needle:?}");
        }
    }

    #[test]
    fn dialogs_render() {
        let mut app = app();
        for (dialog, needle) in [
            (Dialog::About, "Doubling RAM by Believing"),
            (Dialog::ConfirmQuit, "Really halve your RAM?"),
            (Dialog::Bsod, "A fatal exception 0E"),
            (Dialog::Turbo { started: Instant::now() }, "Defragmenting the defragmenter"),
        ] {
            app.dialog = dialog;
            let screen = render(&mut app, 100, 36);
            println!("{screen}");
            assert!(screen.contains(needle), "missing {needle:?}");
        }
    }

    #[test]
    fn turbo_doubles_the_lie_and_wastes_real_ram() {
        let mut app = app();
        let started = Instant::now().checked_sub(Duration::from_secs(10)).unwrap();
        app.dialog = Dialog::Turbo { started };
        app.on_tick();
        let Dialog::Message { lines, .. } = &app.dialog else { panic!("turbo did not finish") };
        if app.turbo_level == 1 {
            assert_eq!(app.multiplier(), 4);
            assert_eq!(app.ballast.mb(), 1 + spec::TURBO_MB);
        } else {
            assert!(lines.iter().any(|l| l.contains("download more RAM")));
        }
    }

    #[test]
    fn tiny_terminal_gets_advice() {
        assert!(render(&mut app(), 40, 10).contains("Try running SoftRAM on it first"));
    }

    #[test]
    fn quit_needs_confirmation() {
        let mut app = app();
        let key = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        app.on_key(key('q'));
        assert!(!app.quit && matches!(app.dialog, Dialog::ConfirmQuit));
        app.on_key(key('n'));
        assert!(!app.quit && matches!(app.dialog, Dialog::None));
        app.on_key(key('q'));
        app.on_key(key('y'));
        assert!(app.quit);
    }
}
