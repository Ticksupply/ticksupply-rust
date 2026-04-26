mod common;

use common::mock_client;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

fn list_item_json(id: &str, name: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "name": name,
        "stream_category": "trades",
        "is_built_in": false,
        "created_at": "2024-01-01T00:00:00Z",
        "version": 1,
        "has_draft": false
    })
}

#[tokio::test]
async fn list_returns_flat_array() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .and(path("/v1/export-schemas"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            list_item_json("sch_abc", "trades-basic"),
            list_item_json("sch_def", "trades-extended"),
        ])))
        .mount(&server)
        .await;

    let items = client.export_schemas().list().await.unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, "sch_abc");
    assert_eq!(items[1].name, "trades-extended");
}

#[tokio::test]
async fn get_returns_detail_with_columns() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .and(path("/v1/export-schemas/sch_abc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "sch_abc",
            "name": "trades-basic",
            "stream_category": "trades",
            "is_built_in": false,
            "created_at": "2024-01-01T00:00:00Z",
            "version": 1,
            "has_draft": false,
            "columns": [
                { "name": "ts", "source": { "field": "E" } }
            ]
        })))
        .mount(&server)
        .await;

    let detail = client.export_schemas().get("sch_abc").await.unwrap();
    assert_eq!(detail.id, "sch_abc");
    assert!(detail.columns.is_array());
}

#[tokio::test]
async fn delete_roundtrip() {
    let (server, client) = mock_client().await;
    Mock::given(method("DELETE"))
        .and(path("/v1/export-schemas/sch_abc"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    client.export_schemas().delete("sch_abc").await.unwrap();
}
