use laravel::config::Section;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_au::{
    AbnRule, AcnRule, AuConfig, AuPostcodeRule, AuServiceProvider, AuState, AuStateRule, BsbRule,
};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct BusinessOnboarding {
    #[validate(required, AbnRule)]
    abn: String,
    #[validate(AcnRule)]
    acn: Option<String>,
    #[validate(required, BsbRule)]
    bsb: String,
    #[validate(required, AuPostcodeRule)]
    postcode: String,
    #[validate(AuPostcodeRule::for_state(AuState::Vic))]
    vic_postcode: Option<String>,
    #[validate(AuStateRule)]
    state: Option<String>,
    #[validate(AuPostcodeRule::matching_state_field("state"))]
    state_postcode: Option<String>,
}

async fn store_business(Valid(form): Valid<BusinessOnboarding>) -> Json<serde_json::Value> {
    Json(json!({
        "abn": form.abn,
        "acn": form.acn,
        "bsb": form.bsb,
        "postcode": form.postcode,
    }))
}

async fn show_config(config: Section<AuConfig>) -> Json<serde_json::Value> {
    Json(json!({
        "default_state": config.default_state.map(AuState::code),
        "gst_rate_bps": config.gst_rate_bps,
    }))
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(AuServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/businesses", store_business);
                route.get("/au-config", show_config);
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn accepts_valid_australian_business_input_including_border_postcodes(app: Application) {
    app.post("/api/businesses")
        .json(json!({
            "abn": "51 824 753 556",
            "acn": "004 085 616",
            "bsb": "063-000",
            "postcode": "3000",
            "vic_postcode": "3121",
            "state": "NT",
            "state_postcode": "0800"
        }))
        .await
        .assert_ok();

    // Shared border postcodes: 2618 valid in both ACT and NSW; 2620 in ACT; 0872 in SA and WA
    for (state, postcode) in [
        ("ACT", "2618"),
        ("NSW", "2618"),
        ("ACT", "2620"),
        ("NSW", "2620"),
        ("NT", "0872"),
        ("SA", "0872"),
        ("WA", "0872"),
    ] {
        app.post("/api/businesses")
            .json(json!({
                "abn": "51 824 753 556",
                "bsb": "063-000",
                "postcode": postcode,
                "state": state,
                "state_postcode": postcode
            }))
            .await
            .assert_ok();
    }
}

#[laravel::test(app = create)]
async fn rejects_invalid_australian_identifiers_states_and_postcodes(app: Application) {
    app.post("/api/businesses")
        .json(json!({
            "abn": "51 824 753 557",
            "acn": "004 085 617",
            "bsb": "06300",
            "postcode": "0500",
            "vic_postcode": "2000",
            "state": "VIC",
            "state_postcode": "4000"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&[
            "abn",
            "acn",
            "bsb",
            "postcode",
            "vic_postcode",
            "state_postcode",
        ])
        .assert_invalid_messages(&[
            ("abn", "Australian Business Number"),
            ("acn", "Australian Company Number"),
            ("bsb", "Australian BSB"),
            ("postcode", "Australian postcode"),
            ("vic_postcode", "VIC"),
            ("state_postcode", "VIC"),
        ]);
}

#[laravel::test(app = create)]
async fn matching_state_field_fails_when_state_is_missing_or_unparseable(app: Application) {
    // Missing state field must fail state_postcode validation (never silently pass)
    app.post("/api/businesses")
        .json(json!({
            "abn": "51 824 753 556",
            "bsb": "063-000",
            "postcode": "3000",
            "state_postcode": "3000"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["state_postcode"]);

    // Unparseable state field must fail BOTH state (AuStateRule) and state_postcode
    app.post("/api/businesses")
        .json(json!({
            "abn": "51 824 753 556",
            "bsb": "063-000",
            "postcode": "3000",
            "state": "NZ",
            "state_postcode": "3000"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["state", "state_postcode"]);
}

#[laravel::test]
async fn loads_au_config_from_environment() {
    let response = configure()
        .with_envs([("AU_DEFAULT_STATE", "VIC"), ("AU_GST_RATE_BPS", "1000")])
        .create()
        .get("/api/au-config")
        .await;

    response.assert_ok();
    response.assert_json(json!({
        "default_state": "VIC",
        "gst_rate_bps": 1000
    }));
}
