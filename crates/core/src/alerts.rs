use crate::state::{AlertPayload, AlertQueueCommand, AppContext, WsMessage};
use std::collections::VecDeque;
use std::time::Duration;
use tokio::sync::mpsc;

pub fn spawn_alert_worker(
    ctx: AppContext,
    mut rx: mpsc::Receiver<AlertQueueCommand>,
) {
    tokio::spawn(async move {
        let mut queue: VecDeque<AlertPayload> = VecDeque::new();
        let max_queue = 25usize;

        loop {
            let next_item = if let Some(item) = queue.pop_front() {
                item
            } else {
                match rx.recv().await {
                    Some(AlertQueueCommand::Enqueue(item)) => item,
                    Some(AlertQueueCommand::SkipCurrent) | Some(AlertQueueCommand::ClearAll) => {
                        ctx.broadcast(WsMessage::AlertClear);
                        continue;
                    }
                    None => break,
                }
            };

            let duration_ms = next_item.duration_ms.clamp(800, 30_000);
            ctx.broadcast(WsMessage::Alert(next_item));

            let timer = tokio::time::sleep(Duration::from_millis(duration_ms));
            tokio::pin!(timer);

            let mut skipped = false;
            loop {
                tokio::select! {
                    _ = &mut timer => break,
                    cmd = rx.recv() => match cmd {
                        Some(AlertQueueCommand::Enqueue(item)) => {
                            if queue.len() >= max_queue {
                                // Drop oldest Join alert first to keep gifts/follows responsive
                                if let Some(pos) = queue.iter().position(|a| a.kind == crate::state::AlertKind::Join) {
                                    queue.remove(pos);
                                } else {
                                    queue.pop_front();
                                }
                            }
                            queue.push_back(item);
                        }
                        Some(AlertQueueCommand::SkipCurrent) => {
                            skipped = true;
                            break;
                        }
                        Some(AlertQueueCommand::ClearAll) => {
                            queue.clear();
                            skipped = true;
                            break;
                        }
                        None => return,
                    }
                }
            }

            ctx.broadcast(WsMessage::AlertClear);

            let delay_ms = {
                let cfg = ctx.config.read().await;
                cfg.alerts.delay_between_ms.clamp(0, 10_000)
            };
            if !skipped && delay_ms > 0 {
                let delay = tokio::time::sleep(Duration::from_millis(delay_ms));
                tokio::pin!(delay);
                loop {
                    tokio::select! {
                        _ = &mut delay => break,
                        cmd = rx.recv() => match cmd {
                            Some(AlertQueueCommand::Enqueue(item)) => {
                                if queue.len() < max_queue {
                                    queue.push_back(item);
                                }
                            }
                            Some(AlertQueueCommand::ClearAll) => {
                                queue.clear();
                                break;
                            }
                            Some(AlertQueueCommand::SkipCurrent) => break,
                            None => return,
                        }
                    }
                }
            }
        }
    });
}
