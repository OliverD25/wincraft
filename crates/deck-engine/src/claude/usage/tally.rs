//! The read buckets summed for one time span: per chat, per model, per
//! day and per hour of the day. Every sum is weighed by model price
//! (`Tokens::weight`); the raw tokens are kept for tooltips.

use std::collections::HashMap;

use super::prices;
use super::state::FileState;
pub use crate::agent::tokens::{ChatUse, ModelUse, Span};

/// Sums the buckets of days `first..=last`.
pub fn span<'a>(files: impl Iterator<Item = &'a FileState>, first: i32, last: i32) -> Span {
    let mut chats: HashMap<&str, ChatUse> = HashMap::new();
    let mut models: HashMap<&str, ModelUse> = HashMap::new();
    let mut days: Vec<(i32, f64)> = (first..=last).map(|day| (day, 0.0)).collect();
    let mut out = Span::default();
    for file in files {
        let chat = chats
            .entry(file.session.as_str())
            .or_insert_with(|| ChatUse {
                session: file.session.clone(),
                folder: file.folder.clone(),
                ..ChatUse::default()
            });
        if !file.subagent {
            if let Some((_, context)) = file.context {
                chat.context = Some(context);
            }
        }
        for bucket in file
            .buckets
            .iter()
            .filter(|b| b.day >= first && b.day <= last)
        {
            let weight = bucket.tokens.weight(&bucket.model);
            let known = prices::known(&bucket.model).is_some();
            chat.tokens.add(&bucket.tokens);
            chat.weight += weight;
            chat.other_model |= !known;
            match chat.models.iter_mut().find(|(m, _)| *m == bucket.model) {
                Some(part) => part.1 += weight,
                None => chat.models.push((bucket.model.clone(), weight)),
            }
            if file.subagent {
                chat.subagent_tokens.add(&bucket.tokens);
                chat.subagent_weight += weight;
            }
            let model = models
                .entry(bucket.model.as_str())
                .or_insert_with(|| ModelUse {
                    model: bucket.model.clone(),
                    known,
                    ..ModelUse::default()
                });
            model.tokens.add(&bucket.tokens);
            model.weight += weight;
            if let Some(day) = days.iter_mut().find(|(day, _)| *day == bucket.day) {
                day.1 += weight;
            }
            out.hours[usize::from(bucket.hour.min(23))] += weight;
            out.tokens.add(&bucket.tokens);
            out.weight += weight;
        }
    }
    out.chats = chats
        .into_values()
        .filter(|c| c.tokens.total() > 0)
        .collect();
    for chat in &mut out.chats {
        chat.models
            .sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    }
    out.chats.sort_by(|a, b| {
        b.weight
            .total_cmp(&a.weight)
            .then_with(|| a.session.cmp(&b.session))
    });
    out.models = models.into_values().collect();
    out.models.sort_by(|a, b| {
        b.weight
            .total_cmp(&a.weight)
            .then_with(|| a.model.cmp(&b.model))
    });
    out.days = days;
    out
}
