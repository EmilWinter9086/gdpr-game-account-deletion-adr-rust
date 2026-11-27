use crate::deletion_policy::{apply_deletion_plan, build_deletion_plan, DeletionPlan, PlayerAccount};
use crate::error_types::ServiceError;
use crate::infrai_client::InfraiClient;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DeletionOutcome {
    pub player_id: String,
    pub plan: DeletionPlan,
    pub revoked_session_ids: Vec<String>,
    pub revoked_key_id: String,
    pub final_account: PlayerAccount,
}

pub struct PlayerPrivacyService {
    infrai: InfraiClient,
}

impl PlayerPrivacyService {
    pub fn new(infrai: InfraiClient) -> Self {
        Self { infrai }
    }

    pub async fn delete_player_account(
        &self,
        mut account: PlayerAccount,
        account_key_id: &str,
    ) -> Result<DeletionOutcome, ServiceError> {
        let plan = build_deletion_plan(&account);
        apply_deletion_plan(&mut account, &plan);

        let sessions = self.infrai.auth_session_list_for_user(&account.player_id).await?;
        let mut revoked_session_ids = Vec::with_capacity(sessions.len());

        for session in sessions {
            self.infrai.auth_session_revoke(&session.id).await?;
            revoked_session_ids.push(session.id);
        }

        self.infrai.account_keys_revoke(account_key_id).await?;

        Ok(DeletionOutcome {
            player_id: account.player_id.clone(),
            plan,
            revoked_session_ids,
            revoked_key_id: account_key_id.to_string(),
            final_account: account,
        })
    }
}
