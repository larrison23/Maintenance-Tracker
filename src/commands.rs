use neo4rs::Graph;
use dialoguer::{Input, Select, MultiSelect};
use uuid::Uuid;
use crate::db::{list_all_components, list_restock_components, merge_node, merge_relationship_by_name, set_needs_restock};

/// Interactive flow for 'mark-restock'
pub async fn restock_by_name_interactive(graph: &Graph) {
    let typed: String = Input::new()
        .with_prompt("Component name")
        .interact_text()
        .unwrap();

    let all = list_all_components(graph).await;
    let typed_lower = typed.to_lowercase();

    let matches: Vec<&crate::models::Component> = all
        .iter()
        .filter(|c| c.name.to_lowercase().contains(&typed_lower))
        .collect();

    let mut options: Vec<String> = matches.iter().map(|c| c.name.clone()).collect();
    options.push("None of these - create new component".to_string());

    let idx = Select::new()
        .with_prompt(if matches.is_empty() {
            "No matches found. Confirm you want to create a new component:"
        } else {
            "Did you mean one of these?"
        })
        .items(&options)
        .interact()
        .unwrap();

    if idx == options.len() - 1 {
        let slug: String = Input::new()
            .with_prompt("Slug for new component")
            .interact_text()
            .unwrap();
        let id = Uuid::new_v4().to_string();
        merge_node(graph, "Component", &id, &typed, Some(&slug)).await;
        set_needs_restock(graph, &typed, true).await;
        println!("Created '{}' and marked it as needing restock.", typed);
    } else {
        let chosen = &matches[idx].name;
        set_needs_restock(graph, chosen, true).await;
        println!("Marked '{}' as needing restock.", chosen);
    }
}

/// Interactive flow for `mark-stocked`
pub async fn mark_stocked_interactive(graph: &Graph) {
    let components = list_restock_components(graph).await;

    if components.is_empty() {
        println!("Nothing needs restocking.");
        return;
    }

    let names: Vec<&str> = components.iter().map(|c| c.name.as_str()).collect();

    let selected_indices = MultiSelect::new()
        .with_prompt("Select components that have been restocked (space to toggle, enter to confirm)")
        .items(&names)
        .interact()
        .unwrap();

    if selected_indices.is_empty() {
        println!("Nothing selected.");
        return;
    }

    for idx in selected_indices {
        set_needs_restock(graph, &components[idx].name, false).await;
        println!("Marked '{}' as restocked.", components[idx].name);
    }
}

/// Interactive flow for `add-node`.
pub async fn add_node_interactive(graph: &Graph) {
    let labels = ["Component", "Procedure", "Kit", "Item"];

    let label_idx = Select::new()
        .with_prompt("Node type")
        .items(&labels)
        .interact()
        .unwrap();
    let label = labels[label_idx];

    let name: String = Input::new()
        .with_prompt("Name")
        .interact_text()
        .unwrap();

    let slug: Option<String> = if label == "Component" {
        Some(
            Input::new()
                .with_prompt("Slug")
                .interact_text()
                .unwrap(),
        )
    } else {
        None
    };

    let id = Uuid::new_v4().to_string();
    merge_node(&graph, label, &id, &name, slug.as_deref()).await;

    println!("Added {}: {} (id: {})", label, name, id);
}

/// Interactive flow for `add-rel`
pub async fn add_relationship_interactive(graph: &Graph) {
    let labels = ["Component", "Procedure", "Kit", "Item"];

    let from_idx = Select::new()
        .with_prompt("From node type")
        .items(&labels)
        .interact()
        .unwrap();
    let from_label = labels[from_idx];

    let from_name: String = Input::new()
        .with_prompt(format!("{} name", from_label))
        .interact_text()
        .unwrap();

    let rel_types = ["USES", "PART_OF"];
    let rel_idx = Select::new()
        .with_prompt("Relationship type")
        .items(&rel_types)
        .interact()
        .unwrap();
    let rel_type = rel_types[rel_idx];

    let to_idx = Select::new()
        .with_prompt("To node type")
        .items(&labels)
        .interact()
        .unwrap();
    let to_label = labels[to_idx];

    let to_name: String = Input::new()
        .with_prompt(format!("{} name", to_label))
        .interact_text()
        .unwrap();

    let success = merge_relationship_by_name(graph, from_label, &from_name, rel_type, to_label, &to_name).await;
    
    if success {
        println!("Added relationship: ({}) -[{}]-> ({})", from_name, rel_type, to_name);
    } else {
        println!(
            "Failed: no relationship found after merge. Check that both '{}' ({}) and '{}' ({}) exist.",
            from_name, from_label, to_name, to_label
        );
    }
}