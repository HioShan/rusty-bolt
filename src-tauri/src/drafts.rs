//! У каждой пары своя последняя общая версия черновика.
//! Решение пользователя относится ровно к двум показанным вариантам.
use crate::library;
use crate::progress::{Place, Progress};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    local: Option<String>,
    remote: Option<String>,
    keep_local: bool,
}

pub type Choices = BTreeMap<String, Choice>;

#[derive(Serialize, Deserialize)]
pub struct Packet {
    // Поля прогресса остаются на верхнем уровне для совместимости с 1.0.
    #[serde(flatten)]
    pub progress: Progress,
    pub choices: Option<Choices>,
}

#[derive(Serialize)]
pub struct Conflict {
    id: String,
    local: Option<Preview>,
    remote: Option<Preview>,
    reason: &'static str,
}

#[derive(Serialize)]
struct Preview {
    // В JavaScript некоторые числа u64 округляются, поэтому передаём строку.
    version: String,
    step: usize,
    screens: usize,
    answered: usize,
    code: Option<String>,
}

fn fingerprint(place: &Place) -> Result<u64, String> {
    let mut hash = DefaultHasher::new();
    serde_json::to_vec(place).map_err(|error| error.to_string())?.hash(&mut hash);
    Ok(hash.finish())
}

fn preview(place: Option<&Place>, version: Option<u64>) -> Option<Preview> {
    let place = place?;
    let answers = place.state.as_array()?;
    let answered = answers.iter().filter(|item| item["verdict"]["correct"] == true).count();
    let code = answers.iter().rev().find_map(|item| {
        let text = item["code"].as_str()?;
        if text.is_empty() || item["code"] == item["given"] {
            return None;
        }
        let mut sample: String = text.chars().take(240).collect();
        if sample.len() < text.len() {
            sample.push('…');
        }
        Some(sample)
    });
    Some(Preview { version: version?.to_string(), step: place.index + 1, screens: place.screens, answered, code })
}

// Те же поля, что у restoreProgress в интерфейсе. Отсутствующие поля
// старого формата заполняются при открытии урока.
fn valid_answer(item: &serde_json::Value) -> bool {
    item.is_object()
        && item.get("code").is_none_or(|value| value.is_string())
        && item.get("tries").is_none_or(|value| value.is_u64())
        && (item["option"].is_null() || item["option"].is_u64())
        && ["word", "given"].iter().all(|key| item[key].is_null() || item[key].is_string())
        && ["picked", "rejected"].iter().all(|key| {
            item.get(key).is_none_or(|value| value.as_array().is_some_and(|ids| ids.iter().all(|id| id.is_u64())))
        })
        && (item["verdict"].is_null() || item["verdict"]["correct"].is_boolean())
}

pub fn compatible(id: &str, place: &Place) -> bool {
    library::find(id).is_ok_and(|source| {
        place.stamp == source.stamp()
            && place.screens == source.screens.len()
            && place.index < place.screens
            && place
                .state
                .as_array()
                .is_some_and(|answers| answers.len() == place.screens && answers.iter().all(valid_answer))
    })
}

// Оба устройства сверяют одни и те же версии, видя их с противоположных сторон.
fn decision(
    a: Option<u64>,
    b: Option<u64>,
    ours: Option<&Choice>,
    theirs: Option<&Choice>,
) -> Result<Option<bool>, &'static str> {
    let a = a.map(|n| n.to_string());
    let b = b.map(|n| n.to_string());
    if ours.is_some_and(|c| c.local != a || c.remote != b) || theirs.is_some_and(|c| c.local != b || c.remote != a)
    {
        return Err("changed");
    }
    if let (Some(left), Some(right)) = (ours, theirs) {
        if left.keep_local == right.keep_local {
            return Err("disagree");
        }
    }
    Ok(ours.map(|c| c.keep_local).or_else(|| theirs.map(|c| !c.keep_local)))
}

pub fn merge(ours: &mut Progress, choices: &Choices, packet: &Packet) -> Result<Vec<Conflict>, String> {
    let peer = &packet.progress;
    let mut conflicts = Vec::new();
    for lesson in library::lessons()? {
        let id = &lesson.id;
        let local = ours.places.get(id);
        let remote = peer.places.get(id);
        if local.is_some_and(|p| !compatible(id, p)) || remote.is_some_and(|p| !compatible(id, p)) {
            conflicts.push(Conflict { id: id.clone(), local: None, remote: None, reason: "incompatible" });
            continue;
        }
        let a = local.map(fingerprint).transpose()?;
        let b = remote.map(fingerprint).transpose()?;
        if a != b {
            // Собеседник мог уже принять наш черновик и продолжить его,
            // даже если мы сами ещё не получили подтверждение.
            let previous = ours.shared_places.get(id).copied();
            let other = peer.shared_places.get(id).copied();
            let base = if other.is_some() && other == a { other } else { previous.or(other) };
            if b == base {
                continue;
            }
            if a != base {
                let choice = match &packet.choices {
                    None => Err("older"),
                    Some(theirs) => decision(a, b, choices.get(id), theirs.get(id)),
                };
                match choice {
                    // Подтверждение придёт, когда увидим эту же версию у соседа.
                    // До тех пор при обрыве связи старый ответ не затрёт выбор.
                    Ok(Some(true)) => continue,
                    Ok(Some(false)) => {}
                    result => {
                        conflicts.push(Conflict {
                            id: id.clone(),
                            local: preview(local, a),
                            remote: preview(remote, b),
                            reason: result.err().unwrap_or("different"),
                        });
                        continue;
                    }
                }
            }
            if let Some(draft) = remote {
                ours.places.insert(id.clone(), draft.clone());
            } else if peer.lessons.contains_key(id) {
                ours.places.remove(id);
            } else {
                // Пропавшая запись без итога урока не означает, что его закончили.
                continue;
            }
        }
        if let Some(value) = b {
            ours.shared_places.insert(id.clone(), value);
        } else {
            ours.shared_places.remove(id);
        }
    }
    ours.merge(peer);
    Ok(conflicts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FIRST: &str = "s0-01-first-program";

    fn device(step: usize) -> Progress {
        let lesson = library::find(FIRST).unwrap();
        let screens = lesson.screens.len();
        let mut state = json!(vec![json!({}); screens]);
        state[step] = json!({"code": "fn main() {}", "verdict": {"correct": true}});
        let draft = Place { seed: u64::MAX, stamp: lesson.stamp(), index: step, screens, state };
        let mut device = Progress::default();
        device.places.insert(FIRST.to_owned(), draft);
        device
    }

    fn packet(source: &Progress, choices: Choices) -> Packet {
        let packet = Packet { progress: source.clone(), choices: Some(choices) };
        serde_json::from_str(&serde_json::to_string(&packet).unwrap()).unwrap()
    }

    fn choose(local: &Progress, remote: &Progress, keep_local: bool) -> Choices {
        let preview =
            merge(&mut local.clone(), &Choices::new(), &packet(remote, Choices::new())).unwrap().remove(0);
        assert_eq!(preview.reason, "different");
        let choice = Choice {
            local: preview.local.map(|p| p.version),
            remote: preview.remote.map(|p| p.version),
            keep_local,
        };
        Choices::from([(FIRST.to_owned(), choice)])
    }

    #[test]
    fn both_sides_apply_the_same_choice_and_resume_the_exact_draft() {
        for keep in [true, false] {
            let (mut pc, mut phone) = (device(4), device(5));
            let selected = if keep { pc.clone() } else { phone.clone() };
            let choice = choose(&pc, &phone, keep);
            let from_pc = packet(&pc, choice.clone());
            let from_phone = packet(&phone, Choices::new());
            assert!(merge(&mut pc, &choice, &from_phone).unwrap().is_empty());
            assert!(merge(&mut phone, &Choices::new(), &from_pc).unwrap().is_empty());
            assert_eq!(pc.places, selected.places);
            assert_eq!(phone.places, selected.places);
            assert!(merge(&mut pc, &Choices::new(), &packet(&phone, Choices::new())).unwrap().is_empty());
            phone.places.get_mut(FIRST).unwrap().index = 6;
            assert!(merge(&mut pc, &Choices::new(), &packet(&phone, Choices::new())).unwrap().is_empty());
            assert_eq!(pc.places, phone.places);
        }
    }

    #[test]
    fn stale_opposing_and_unconfirmed_choices_cannot_overwrite_edits() {
        let (mut pc, mut phone) = (device(4), device(5));
        let choice = choose(&pc, &phone, true);
        let same = choose(&phone, &pc, true);
        assert_eq!(merge(&mut pc, &choice, &packet(&phone, same)).unwrap()[0].reason, "disagree");
        let unchanged = packet(&phone, Choices::new());
        assert!(merge(&mut pc, &choice, &unchanged).unwrap().is_empty());
        assert_eq!(merge(&mut pc, &Choices::new(), &unchanged).unwrap().len(), 1);
        phone.places.get_mut(FIRST).unwrap().state[5]["code"] = json!("edited");
        assert_eq!(merge(&mut pc, &choice, &packet(&phone, Choices::new())).unwrap()[0].reason, "changed");
        assert_eq!(merge(&mut phone, &Choices::new(), &packet(&pc, choice)).unwrap()[0].reason, "changed");
        assert_eq!(pc.places[FIRST].index, 4);
        assert_eq!(phone.places[FIRST].state[5]["code"], "edited");
    }

    #[test]
    fn choosing_after_completion_never_removes_the_result() {
        for keep_draft in [true, false] {
            let mut pc = device(4);
            let mut phone = device(5);
            let previous = fingerprint(&pc.places[FIRST]).unwrap();
            pc.shared_places.insert(FIRST.into(), previous);
            phone.shared_places.insert(FIRST.into(), previous);
            pc.places.clear();
            pc.adopt_marks(&BTreeMap::from([(FIRST.into(), "2026-12-24".into())]));
            let choice = choose(&phone, &pc, keep_draft);
            let from_phone = packet(&phone, choice.clone());
            let from_pc = packet(&pc, Choices::new());
            assert!(merge(&mut pc, &Choices::new(), &from_phone).unwrap().is_empty());
            assert!(merge(&mut phone, &choice, &from_pc).unwrap().is_empty());
            assert_eq!(phone.places.contains_key(FIRST), keep_draft);
            assert_eq!(pc.places, phone.places);
            assert!(pc.lessons.contains_key(FIRST));
            assert_eq!(pc.lessons, phone.lessons);
        }
    }

    #[test]
    fn older_peers_and_changed_lessons_keep_both_drafts() {
        let (mut pc, mut phone) = (device(4), device(5));
        let old: Packet = serde_json::from_str(&serde_json::to_string(&phone).unwrap()).unwrap();
        assert_eq!(merge(&mut pc, &Choices::new(), &old).unwrap()[0].reason, "older");
        let encoded = serde_json::to_string(&packet(&pc, Choices::new())).unwrap();
        assert_eq!(serde_json::from_str::<Progress>(&encoded).unwrap(), pc);
        let choice = choose(&pc, &phone, false);
        phone.places.get_mut(FIRST).unwrap().stamp = 0;
        assert_eq!(merge(&mut pc, &choice, &packet(&phone, Choices::new())).unwrap()[0].reason, "incompatible");
        assert_eq!(pc.places, device(4).places);
    }
}
