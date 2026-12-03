use laravel::testing::prelude::*;

#[laravel::test]
async fn health_is_ok(app: Application) {
    app.get("/health")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok", "rules": 10 }));
}

#[laravel::test]
async fn rules_lists_all_ten(app: Application) {
    app.get("/rules")
        .await
        .assert_ok()
        .assert_json(json!({ "count": 10, "data": [{ "id": "MD-001" }] }));
}

#[laravel::test]
async fn a_rule_has_links_to_both_handbook_pages(app: Application) {
    app.get("/rules/MD-004").await.assert_ok().assert_json(json!({
        "id": "MD-004",
        "severity": "High",
        "links": {
            "en": "https://github.com/midadcode/laravel-handbook/blob/main/rules/en/MD-004.md",
            "ar": "https://github.com/midadcode/laravel-handbook/blob/main/rules/ar/MD-004.md"
        }
    }));
}

#[laravel::test]
async fn rule_ids_ignore_case(app: Application) {
    app.get("/rules/md-010")
        .await
        .assert_ok()
        .assert_json(json!({ "id": "MD-010" }));
}

#[laravel::test]
async fn unknown_rule_is_404(app: Application) {
    app.get("/rules/MD-999").await.assert_not_found();
}

#[laravel::test]
fn data_matches_the_documented_ids() {
    let ids: Vec<_> = app::rules::all().iter().map(|r| r.id.clone()).collect();
    let expected: Vec<String> = (1..=10).map(|n| format!("MD-{n:03}")).collect();
    assert_eq!(ids, expected);
}
