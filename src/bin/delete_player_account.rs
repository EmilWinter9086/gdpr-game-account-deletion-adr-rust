use gdpr_game_account_deletion_adr_rust::deletion_policy::{AssetState, EventState, LiveEvent, ModerationCase, ModerationState, PlayerAccount, PlayerAsset};
use gdpr_game_account_deletion_adr_rust::error_types::ServiceError;
use gdpr_game_account_deletion_adr_rust::infrai_client::InfraiClient;
use gdpr_game_account_deletion_adr_rust::player_privacy_service::PlayerPrivacyService;

#[tokio::main]
async fn main() -> Result<(), ServiceError> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: cargo run -- <player_id> <account_key_id>");
        std::process::exit(1);
    }

    let player_id = args[1].clone();
    let account_key_id = args[2].clone();

    let infrai = InfraiClient::from_env()?;
    let service = PlayerPrivacyService::new(infrai);

    let account = PlayerAccount {
        player_id: player_id.clone(),
        assets: vec![
            PlayerAsset {
                asset_id: "ugc-skin-21".to_string(),
                state: AssetState::Active,
            },
            PlayerAsset {
                asset_id: "ugc-banner-8".to_string(),
                state: AssetState::Active,
            },
        ],
        events: vec![
            LiveEvent {
                event_id: "tournament-88".to_string(),
                state: EventState::Live,
            },
            LiveEvent {
                event_id: "showcase-13".to_string(),
                state: EventState::Finished,
            },
        ],
        moderation_cases: vec![ModerationCase {
            case_id: "mod-17".to_string(),
            state: ModerationState::Open,
        }],
    };

    let outcome = service.delete_player_account(account, &account_key_id).await?;
    println!("{}", serde_json::to_string_pretty(&outcome)?);
    Ok(())
}
