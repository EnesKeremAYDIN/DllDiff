use crate::{
    core::{
        comparator,
        models::{Image, Report},
        pe_parser,
    },
    storage::{self, HistoryItem},
};
use egui::Context;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    thread,
};

#[derive(Debug)]
pub enum Event {
    Progress {
        slot: usize,
        generation: u64,
        progress: pe_parser::ReadProgress,
    },
    Loaded {
        slot: usize,
        generation: u64,
        result: Result<Arc<Image>, String>,
    },
    Compared {
        generation: u64,
        report: Arc<Report>,
        history: Box<Result<HistoryItem, String>>,
    },
    Opened(Result<Arc<Report>, String>),
    Saved(Result<String, String>),
}
pub fn load(
    slot: usize,
    generation: u64,
    path: PathBuf,
    cancel: Arc<AtomicBool>,
    tx: Sender<Event>,
    ctx: Context,
) {
    thread::spawn(move || {
        let result = pe_parser::analyze_with_progress(&path, &cancel, |progress| {
            let _ = tx.send(Event::Progress {
                slot,
                generation,
                progress,
            });
            ctx.request_repaint();
        })
        .map(Arc::new)
        .map_err(|e| e.to_string());
        if !cancel.load(Ordering::Relaxed) {
            let _ = tx.send(Event::Loaded {
                slot,
                generation,
                result,
            });
            ctx.request_repaint();
        }
    });
}
pub fn compare(
    generation: u64,
    old: Arc<Image>,
    new: Arc<Image>,
    cancel: Arc<AtomicBool>,
    tx: Sender<Event>,
    ctx: Context,
) {
    thread::spawn(move || {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let Some(report) = comparator::compare_cancellable(&old, &new, &cancel) else {
            return;
        };
        if !cancel.load(Ordering::Relaxed) {
            let history = storage::store_report(&report);
            if !cancel.load(Ordering::Relaxed) {
                let _ = tx.send(Event::Compared {
                    generation,
                    report: Arc::new(report),
                    history: Box::new(history),
                });
                ctx.request_repaint();
            }
        }
    });
}
pub fn open_history(id: String, tx: Sender<Event>, ctx: Context) {
    thread::spawn(move || {
        let result = storage::report(&id).map(Arc::new);
        let _ = tx.send(Event::Opened(result));
        ctx.request_repaint();
    });
}

pub fn save_report(report: Arc<Report>, path: PathBuf, tx: Sender<Event>, ctx: Context) {
    thread::spawn(move || {
        let result = crate::core::report::save(&report, &path)
            .map(|()| path.display().to_string())
            .map_err(|e| e.to_string());
        let _ = tx.send(Event::Saved(result));
        ctx.request_repaint();
    });
}
