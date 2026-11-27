use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetState {
    Active,
    Redacted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventState {
    Scheduled,
    Live,
    Cancelled,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModerationState {
    Open,
    FrozenForAudit,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAsset {
    pub asset_id: String,
    pub state: AssetState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveEvent {
    pub event_id: String,
    pub state: EventState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModerationCase {
    pub case_id: String,
    pub state: ModerationState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAccount {
    pub player_id: String,
    pub assets: Vec<PlayerAsset>,
    pub events: Vec<LiveEvent>,
    pub moderation_cases: Vec<ModerationCase>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeletionPlan {
    pub player_id: String,
    pub redacted_asset_ids: Vec<String>,
    pub cancelled_event_ids: Vec<String>,
    pub frozen_case_ids: Vec<String>,
}

pub fn build_deletion_plan(account: &PlayerAccount) -> DeletionPlan {
    let redacted_asset_ids = account
        .assets
        .iter()
        .filter(|asset| asset.state == AssetState::Active)
        .map(|asset| asset.asset_id.clone())
        .collect();

    let cancelled_event_ids = account
        .events
        .iter()
        .filter(|event| event.state == EventState::Live || event.state == EventState::Scheduled)
        .map(|event| event.event_id.clone())
        .collect();

    let frozen_case_ids = account
        .moderation_cases
        .iter()
        .filter(|case| case.state == ModerationState::Open)
        .map(|case| case.case_id.clone())
        .collect();

    DeletionPlan {
        player_id: account.player_id.clone(),
        redacted_asset_ids,
        cancelled_event_ids,
        frozen_case_ids,
    }
}

pub fn apply_deletion_plan(account: &mut PlayerAccount, plan: &DeletionPlan) {
    for asset in &mut account.assets {
        if plan.redacted_asset_ids.contains(&asset.asset_id) {
            asset.state = AssetState::Redacted;
        }
    }

    for event in &mut account.events {
        if plan.cancelled_event_ids.contains(&event.event_id) {
            event.state = EventState::Cancelled;
        }
    }

    for case_item in &mut account.moderation_cases {
        if plan.frozen_case_ids.contains(&case_item.case_id) {
            case_item.state = ModerationState::FrozenForAudit;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletion_plan_redacts_assets_cancels_events_and_revokes_access() {
        let mut account = PlayerAccount {
            player_id: "player-42".to_string(),
            assets: vec![
                PlayerAsset {
                    asset_id: "skin-1".to_string(),
                    state: AssetState::Active,
                },
                PlayerAsset {
                    asset_id: "map-7".to_string(),
                    state: AssetState::Active,
                },
            ],
            events: vec![LiveEvent {
                event_id: "event-9".to_string(),
                state: EventState::Live,
            }],
            moderation_cases: vec![ModerationCase {
                case_id: "case-3".to_string(),
                state: ModerationState::Open,
            }],
        };

        let plan = build_deletion_plan(&account);
        assert_eq!(plan.redacted_asset_ids, vec!["skin-1".to_string(), "map-7".to_string()]);
        assert_eq!(plan.cancelled_event_ids, vec!["event-9".to_string()]);
        assert_eq!(plan.frozen_case_ids, vec!["case-3".to_string()]);

        apply_deletion_plan(&mut account, &plan);

        assert_eq!(account.assets[0].state, AssetState::Redacted);
        assert_eq!(account.assets[1].state, AssetState::Redacted);
        assert_eq!(account.events[0].state, EventState::Cancelled);
        assert_eq!(account.moderation_cases[0].state, ModerationState::FrozenForAudit);
    }
}
