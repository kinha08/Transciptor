#![windows_subsystem = "windows"]
mod engine;
use eframe::egui::*;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};

const LANG: &[(&str, &str)] = &[
    ("Automático", "auto"),
    ("Português", "pt"),
    ("Inglês", "en"),
    ("Espanhol", "es"),
    ("Francês", "fr"),
    ("Alemão", "de"),
    ("Italiano", "it"),
    ("Japonês", "ja"),
    ("Chinês", "zh"),
    ("Coreano", "ko"),
    ("Russo", "ru"),
    ("Árabe", "ar"),
    ("Hindi", "hi"),
    ("Holandês", "nl"),
    ("Turco", "tr"),
    ("Polonês", "pl"),
    ("Ucraniano", "uk"),
];
const MODELS: &[(&str, &str)] = &[
    ("Base  ·  148 MB", "base"),
    ("Small  ·  488 MB", "small"),
    ("Medium  ·  1,5 GB", "medium"),
    ("Large v3 Turbo  ·  1,6 GB", "large-v3-turbo"),
];
const INK: Color32 = Color32::from_rgb(29, 33, 54);
const MUTED: Color32 = Color32::from_rgb(97, 105, 132);
const PURPLE: Color32 = Color32::from_rgb(98, 73, 222);
const SOFT: Color32 = Color32::from_rgb(241, 238, 255);
const LINE: Color32 = Color32::from_rgb(223, 227, 239);
const GREEN: Color32 = Color32::from_rgb(20, 125, 98);
const RED: Color32 = Color32::from_rgb(181, 55, 65);
fn label(s: impl Into<String>, size: f32, c: Color32) -> RichText {
    RichText::new(s).size(size).color(c)
}
fn button(ui: &mut Ui, title: &str, w: f32, primary: bool) -> Response {
    ui.add_sized(
        [w, 36.],
        Button::new(label(
            title,
            15.,
            if primary { Color32::WHITE } else { PURPLE },
        ))
        .fill(if primary { PURPLE } else { SOFT })
        .stroke(Stroke::NONE)
        .corner_radius(9),
    )
}
fn wave(p: &Painter, pos: Pos2, n: i32, scale: f32, color: Color32) {
    for i in -n..=n {
        let h = scale
            * (3. + (i as f32 * 1.7).cos().abs() * 15.)
            * (1. - 0.68 * (i.abs() as f32 / n as f32));
        let x = pos.x + i as f32 * 6. * scale;
        p.rect_filled(
            Rect::from_center_size(pos2(x, pos.y), vec2(scale * 3.5, h * 2.)),
            5,
            color,
        );
    }
}
fn combo(ui: &mut Ui, title: &str, values: &[(&str, &str)], idx: &mut usize) {
    ui.label(label(title, 14., MUTED));
    ComboBox::from_id_salt(title)
        .width(ui.available_width())
        .selected_text(values[*idx].0)
        .show_ui(ui, |ui| {
            for (i, (name, _)) in values.iter().enumerate() {
                ui.selectable_value(idx, i, *name);
            }
        });
}
#[derive(Default)]
struct Item {
    path: PathBuf,
    text: String,
    error: String,
}
enum Update {
    Stage(String),
    Done(engine::Result<String>),
}
struct Job {
    index: usize,
    rx: mpsc::Receiver<Update>,
    cancel: Arc<AtomicBool>,
    stage: String,
    worker: thread::JoinHandle<()>,
}
#[derive(Default)]
struct App {
    logo: Option<TextureHandle>,
    files: Vec<Item>,
    selected: usize,
    lang: usize,
    model: usize,
    job: Option<Job>,
    queue: std::collections::VecDeque<usize>,
    notice: Option<(Instant, String)>,
    confirm: bool,
}
impl App {
    fn notify(&mut self, msg: impl Into<String>) {
        self.notice = Some((Instant::now(), msg.into()))
    }
    fn add(&mut self, paths: Vec<PathBuf>) {
        let first = self.files.len();
        for path in paths {
            if path.is_file() && !self.files.iter().any(|f| f.path == path) {
                self.files.push(Item {
                    path,
                    ..Default::default()
                })
            }
        }
        if self.files.len() > first && self.job.is_none() {
            self.selected = first
        }
    }
    fn tick(&mut self, ctx: &Context) {
        if let Some(j) = &mut self.job {
            ctx.request_repaint_after(Duration::from_millis(100));
            let result = match j.rx.try_recv() {
                Ok(Update::Stage(s)) => {
                    j.stage = s;
                    return;
                }
                Ok(Update::Done(r)) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => Err("Processamento interrompido".into()),
            };
            let f = &mut self.files[j.index];
            if j.cancel.load(Ordering::Relaxed) {
                f.error = "Cancelado".into()
            } else {
                match result {
                    Ok(t) => f.text = t,
                    Err(e) => {
                        f.error = e;
                        if f.error.starts_with("Instalação") {
                            self.queue.clear()
                        }
                    }
                }
            }
            self.job = None;
        }
        if let Some(index) = self.queue.pop_front() {
            self.files[index].error.clear();
            let path = self.files[index].path.clone();
            let (tx, rx) = mpsc::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let stop = cancel.clone();
            let (lang, model) = (LANG[self.lang].1, MODELS[self.model].1);
            let worker = thread::spawn(move || {
                let r = engine::transcribe(&path, lang, model, &stop, |s| {
                    let _ = tx.send(Update::Stage(s.into()));
                });
                let _ = tx.send(Update::Done(r));
            });
            self.job = Some(Job {
                worker,
                index,
                rx,
                cancel,
                stage: "Preparando…".into(),
            });
            ctx.request_repaint();
        }
    }
    fn sidebar(&mut self, ui: &mut Ui) {
        ui.label(label("Arquivos", 21., INK).strong());
        ui.add_space(5.);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 108.), Sense::click());
        let p = ui.painter();
        p.rect_filled(
            rect,
            13,
            if resp.hovered() {
                Color32::from_rgb(231, 225, 255)
            } else {
                SOFT
            },
        );
        let center = rect.center();
        p.text(
            center - vec2(0., 27.),
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(30.),
            PURPLE,
        );
        p.text(
            center + vec2(0., 3.),
            Align2::CENTER_CENTER,
            "Adicionar áudio ou vídeo",
            FontId::proportional(16.),
            PURPLE,
        );
        p.text(
            center + vec2(0., 27.),
            Align2::CENTER_CENTER,
            "ou arraste os arquivos aqui",
            FontId::proportional(13.),
            MUTED,
        );
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            match engine::dialog(false) {
                Ok(paths) => self.add(paths),
                Err(e) => self.notify(e),
            }
        }
        ui.add_space(6.);
        let busy = self.job.is_some();
        let height = (ui.available_height() - 246.).max(65.);
        ScrollArea::vertical()
            .id_salt("queue")
            .auto_shrink([false, false])
            .max_height(height)
            .show(ui, |ui| {
                if self.files.is_empty() {
                    ui.label(label("MP3, OGG, M4A, WAV, MP4, MKV e mais", 13., MUTED));
                }
                for (i, f) in self.files.iter().enumerate() {
                    let active = self.selected == i;
                    let (r, res) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 53.), Sense::click());
                    let p = ui.painter_at(r.shrink(1.));
                    p.rect_filled(
                        r,
                        8,
                        if active {
                            SOFT
                        } else if res.hovered() {
                            Color32::from_gray(247)
                        } else {
                            Color32::WHITE
                        },
                    );
                    let name = f.path.file_name().unwrap_or_default().to_string_lossy();
                    let title = if name.chars().count() > 30 {
                        format!("{}…", name.chars().take(28).collect::<String>())
                    } else {
                        name.to_string()
                    };
                    p.text(
                        r.min + vec2(10., 5.),
                        Align2::LEFT_TOP,
                        title,
                        FontId::proportional(15.),
                        INK,
                    );
                    let (s, c) = if self.job.as_ref().is_some_and(|j| j.index == i) {
                        ("Processando…", PURPLE)
                    } else if self.queue.contains(&i) {
                        ("Na fila", PURPLE)
                    } else if !f.error.is_empty() {
                        ("Interrompido", RED)
                    } else if !f.text.is_empty() {
                        ("Concluído", GREEN)
                    } else {
                        ("Pronto para transcrever", MUTED)
                    };
                    p.text(
                        r.min + vec2(10., 28.),
                        Align2::LEFT_TOP,
                        s,
                        FontId::proportional(13.),
                        c,
                    );
                    if res.on_hover_text(f.path.display().to_string()).clicked() {
                        self.selected = i
                    }
                }
            });
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            if let Some(j) = &self.job {
                if button(ui, "Cancelar fila", ui.available_width(), false).clicked() {
                    j.cancel.store(true, Ordering::Relaxed);
                    self.queue.clear();
                }
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(label(&j.stage, 13., PURPLE));
                });
            } else {
                let pending = self.files.iter().filter(|f| f.text.is_empty()).count();
                ui.add_enabled_ui(pending > 0, |ui| {
                    let title = if pending > 1 {
                        format!("Transcrever {pending} arquivos")
                    } else {
                        "Transcrever".into()
                    };
                    if button(ui, &title, ui.available_width(), true).clicked() {
                        self.queue = self
                            .files
                            .iter()
                            .enumerate()
                            .filter_map(|(i, f)| f.text.is_empty().then_some(i))
                            .collect();
                        if let Some(i) = self.queue.front() {
                            self.selected = *i
                        }
                        ui.ctx().request_repaint();
                    }
                });
                ui.label(label("Download automático no primeiro uso", 12.5, MUTED));
            }
            ui.add_space(4.);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 145.),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        combo(ui, "Idioma falado", LANG, &mut self.lang);
                        ui.add_space(6.);
                        combo(ui, "Modelo Whisper", MODELS, &mut self.model);
                    });
                },
            );
        });
    }
    fn editor(&mut self, ui: &mut Ui) {
        let has = self
            .files
            .get(self.selected)
            .is_some_and(|f| !f.text.is_empty());
        ui.horizontal(|ui| {
            ui.label(label("Transcrição", 23., INK).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(has, |ui| {
                    if button(ui, "Copiar texto", 115., true).clicked() {
                        ui.ctx().copy_text(self.files[self.selected].text.clone());
                        self.notify("Texto copiado");
                    }
                    if button(ui, "Salvar TXT", 100., false).clicked() {
                        match engine::dialog(true) {
                            Ok(paths) => {
                                if let Some(p) = paths.first() {
                                    match std::fs::write(p, &self.files[self.selected].text) {
                                        Ok(()) => self.notify("Arquivo salvo"),
                                        Err(e) => self.notify(e.to_string()),
                                    }
                                }
                            }
                            Err(e) => self.notify(e),
                        }
                    }
                });
            });
        });
        ui.add_space(10.);
        ui.separator();
        let Some(f) = self.files.get_mut(self.selected) else {
            let pos = ui.available_rect_before_wrap().center();
            let p = ui.painter();
            wave(p, pos - vec2(0., 48.), 14, 1.65, PURPLE);
            p.text(
                pos + vec2(0., 18.),
                Align2::CENTER_CENTER,
                "Sua transcrição aparecerá aqui",
                FontId::proportional(21.),
                INK,
            );
            p.text(
                pos + vec2(0., 51.),
                Align2::CENTER_CENTER,
                "Adicione um arquivo e clique em Transcrever.",
                FontId::proportional(15.),
                MUTED,
            );
            return;
        };
        ui.horizontal(|ui| {
            if self.job.is_none() && ui.button("Remover").clicked() {
                self.confirm = true
            }
            ui.add(
                Label::new(label(
                    f.path.file_name().unwrap_or_default().to_string_lossy(),
                    14.,
                    MUTED,
                ))
                .truncate(),
            );
        });
        if !f.error.is_empty() {
            ui.label(label(&f.error, 14., RED));
        }
        let working = self.job.as_ref().is_some_and(|j| j.index == self.selected)
            || self.queue.contains(&self.selected);
        ui.add_space(5.);
        let h = (ui.available_height() - 38.).max(40.);
        ScrollArea::vertical()
            .id_salt(("text", self.selected))
            .max_height(h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_enabled(
                    !working,
                    TextEdit::multiline(&mut f.text)
                        .id_salt(&f.path)
                        .frame(false)
                        .desired_width(f32::INFINITY)
                        .desired_rows(20)
                        .font(FontId::proportional(18.))
                        .hint_text(if working {
                            "Aguarde a transcrição…"
                        } else {
                            "O texto poderá ser editado aqui."
                        }),
                );
            });
        ui.separator();
        ui.label(label(
            format!(
                "{} palavras    ·    {} caracteres",
                f.text.split_whitespace().count(),
                f.text.chars().count()
            ),
            13.,
            MUTED,
        ));
    }
}
impl Drop for App {
    fn drop(&mut self) {
        if let Some(j) = self.job.take() {
            j.cancel.store(true, Ordering::Relaxed);
            let _ = j.worker.join();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.tick(ctx);
        if !self.confirm {
            self.add(ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            }))
        }
        TopBottomPanel::top("brand")
            .frame(
                Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(Margin::symmetric(26, 16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = &self.logo {
                        ui.image((logo.id(), vec2(38., 38.)));
                    }
                    ui.label(label("Transciptor", 24., INK).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(label("Whisper  ·  Processamento local", 14., GREEN));
                        let (r, _) = ui.allocate_exact_size(vec2(9., 9.), Sense::hover());
                        ui.painter().circle_filled(r.center(), 4., GREEN);
                    });
                });
            });
        let card = || {
            Frame::new()
                .fill(Color32::WHITE)
                .stroke(Stroke::new(1_f32, LINE))
                .corner_radius(16)
                .inner_margin(21)
        };
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(Color32::from_rgb(245, 246, 251))
                    .inner_margin(20),
            )
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    let h = ui.available_height();
                    card().show(ui, |ui| {
                        ui.set_width(267.);
                        ui.set_height(h - 44.);
                        ui.with_layout(Layout::top_down(Align::Min), |ui| self.sidebar(ui));
                    });
                    ui.add_space(10.);
                    card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_height(h - 44.);
                        ui.with_layout(Layout::top_down(Align::Min), |ui| self.editor(ui));
                    });
                });
            });
        if self.confirm {
            Modal::new("remove".into()).show(ctx, |ui| {
                ui.heading("Remover da lista?");
                ui.label("O texto não salvo será perdido. O arquivo original será mantido.");
                ui.horizontal(|ui| {
                    if ui.button("Voltar").clicked() {
                        self.confirm = false
                    }
                    if ui.button("Remover").clicked() {
                        self.files.remove(self.selected);
                        self.selected = self.selected.saturating_sub(1);
                        self.confirm = false
                    }
                });
            });
        }
        if let Some((when, msg)) = &self.notice {
            if when.elapsed() < Duration::from_secs(4) {
                Area::new("notice".into())
                    .anchor(Align2::CENTER_BOTTOM, [0., -24.])
                    .order(Order::Foreground)
                    .show(ctx, |ui| {
                        Frame::new()
                            .fill(INK)
                            .inner_margin(12)
                            .corner_radius(10)
                            .show(ui, |ui| {
                                ui.set_max_width(460.);
                                ui.label(label(msg, 15., Color32::WHITE));
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(200));
            } else {
                self.notice = None
            }
        }
    }
}
fn main() -> eframe::Result {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../logo.png")).expect("embedded icon");
    let logo =
        ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1100., 735.])
            .with_min_inner_size([910., 640.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Transciptor",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
                let mut fonts = FontDefinitions::default();
                fonts
                    .font_data
                    .insert("Segoe".into(), FontData::from_owned(data).into());
                fonts
                    .families
                    .get_mut(&FontFamily::Proportional)
                    .unwrap()
                    .insert(0, "Segoe".into());
                ctx.set_fonts(fonts);
            }
            ctx.set_visuals(Visuals::light());
            ctx.style_mut(|style| {
                style.spacing.item_spacing = vec2(8., 6.);
                style.spacing.interact_size.y = 32.;
                style.spacing.button_padding = vec2(9., 5.);
                style.visuals.override_text_color = Some(INK);
                style.visuals.selection.bg_fill = Color32::from_rgb(208, 201, 255);
                style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(245, 246, 251);
                style.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(245, 246, 251);
                style.visuals.widgets.inactive.bg_stroke = Stroke::new(1_f32, LINE);
                style
                    .text_styles
                    .insert(TextStyle::Button, FontId::proportional(15.));
            });
            let mut app = App::default();
            app.logo = Some(ctx.load_texture("logo", logo, TextureOptions::LINEAR));
            Ok(Box::new(app))
        }),
    )
}
