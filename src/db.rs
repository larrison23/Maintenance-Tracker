use neo4rs::{query, Graph};
use crate::models::{Component, row_to_component};

// Returns every Component node in the graph
pub async fn list_all_components(graph: &Graph) -> Vec<Component> {
    let mut result = graph
        .execute(query(
            "MATCH (c:Component) RETURN c.id AS id, c.name AS name, c.slug AS slug, coalesce(c.needs_restock, false) AS needs_restock",
        ))
        .await
        .unwrap();

    let mut components = Vec::new();
    while let Ok(Some(row)) = result.next().await {
        components.push(row_to_component(&row));
    }
    components
}

// Returns only Components where restock == true
pub async fn list_restock_components(graph: &Graph) -> Vec<Component> {
    let mut result = graph
        .execute(query(
            "MATCH (c:Component) WHERE c.needs_restock = true
                RETURN c.id AS id, c.name AS name, c.slug AS slug, c.needs_restock AS needs_restock",
        ))
        .await
        .unwrap();

    let mut components = Vec::new();
    while let Ok(Some(row)) = result.next().await {
        components.push(row_to_component(&row));
    }
    components
}

// Merges a procedure by name with technique ref
pub async fn merge_procedure(graph: &Graph, id: &str, name: &str, technique_ref: &str) {
    graph
        .run(
            query("MERGE (p:Procedure {name: $name}) SET p.id = $id, p.technique_ref = $technique_ref")
            .param("id", id)
            .param("name", name)
            .param("technique_ref", technique_ref),
        )
        .await
        .unwrap();
}

// Merges a node by id of the given `label`, sets slug if available
// TODO: Make this merge by name and maybe make it specific to component
pub async fn merge_node(graph: &Graph, label: &str, id: &str, name:&str, slug: Option<&str>) {
    let cypher = format!(
        "MERGE (n:{label} {{id: $id}}) SET n.name = $name{}",
        if slug.is_some() { ", n.slug = $slug" } else { "" }
    );

    let q = query(&cypher).param("id", id).param("name", name);
    let q = if let Some(s) = slug { q.param("slug", s)} else { q };
    graph.run(q).await.unwrap();
}

// Merges a relationship between two existing nodes, matched by name
// Returns true if successful
pub async fn merge_relationship_by_name(
    graph: &Graph,
    from_label: &str,
    from_name: &str,
    rel_type: &str,
    to_label: &str,
    to_name: &str,
) -> bool {
    let cypher = format!(
        "MATCH (a:{from_label} {{name: $from_name}}), (b:{to_label} {{name:$to_name}})
         MERGE (a)-[:{rel_type}]->(b)"
    );
    graph
        .run(
            query(&cypher)
                .param("from_name", from_name)
                .param("to_name", to_name))
        .await
        .unwrap();

    let verify_cypher = format!(
        "MATCH (a:{from_label} {{name: $from_name}})-[:{rel_type}]->(b:{to_label} {{name: $to_name}})
         RETURN count(*) AS found"
    );
    let mut result = graph
        .execute(
            query(&verify_cypher)
                .param("from_name", from_name)
                .param("to_name", to_name),
        )
        .await
        .unwrap();

    if let Ok(Some(row)) = result.next().await {
        let found: i64 = row.get("found").unwrap();
        found > 0
    } else {
        false
    }
}

// Sets restock == true on a Component, matched by name
pub async fn set_needs_restock(graph: &Graph, name: &str, value: bool) {
    graph
        .run(
            query("MATCH (c:Component {name: $name}) SET c.needs_restock = $value")
            .param("name", name)
            .param("value", value),
        )
        .await
        .unwrap();
}