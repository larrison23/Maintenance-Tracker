use neo4rs::Graph;
use dialoguer::{Input, Select, MultiSelect, Confirm};
use uuid::Uuid;
use strsim::jaro_winkler;

use crate::models::{Component, Named};
use crate::db::{list_all_components, list_restock_components, merge_node, merge_relationship_by_name, set_needs_restock};

const FUZZY_MATCH_THRESHOLD: f64 = 0.6;
const MIN_LENGTH_RATIO: f64 = 0.5;

/// Ranks components by similarity to typed
fn rank_by_similarity<'a, T: Named>(typed: &str, candidates: &'a [T]) -> Vec<(&'a T, f64)> {
    let typed_lower = typed.to_lowercase();
    let typed_len = typed_lower.chars().count() as f64;

    let mut scored: Vec<(&T, f64)> = candidates
        .iter()
        .filter(|c| {
            let candidate_len = c.name().chars().count() as f64;
            let shorter = typed_len.min(candidate_len);
            let longer = typed_len.max(candidate_len);
            shorter / longer >= MIN_LENGTH_RATIO
        })
        .map(|c| (c, jaro_winkler(&typed.to_lowercase(), &c.name().to_lowercase())))
        .filter(|(_, score)| *score >= FUZZY_MATCH_THRESHOLD)
        .collect();

    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    scored
}

pub enum Resolution<'a, T> {
    Existing(&'a T),
    CreateNew(String),
}

fn resolve_selection<'a, T>(
    typed: &str,
    ranked: &[(&'a T, f64)],
    selected_idx: usize,
) -> Resolution<'a, T> {
    if selected_idx < ranked.len() {
        Resolution::Existing(ranked[selected_idx].0)
    } else {
        Resolution::CreateNew(typed.to_string())
    }
}

/// Shared prompt: shows ranked matches + a "create new" option, returns chosen index
fn select_with_create_new<T: Named>(ranked: &[(&T, f64)], typed: &str) -> usize {
    let mut options: Vec<String> = ranked
        .iter()
        .map(|(c, score)| format!("{} ({:.2})", c.name(), score))
        .collect();
    options.push(format!("None of these - create new: {}", typed));

    Select::new()
        .with_prompt("Did you mean one of these?")
        .items(&options)
        .interact()
        .unwrap()
}

// Interactive procedure creation flow
pub async fn create_procedure_interactive(graph: &Graph) {
    // --- Procedure ---
    let proc_name: String = Input::new().with_prompt("Procedure name").interact_text().unwrap();
    let proc_candidates: Vec<Component> = vec![]; // TODO: Procedure list
    let proc_ranked = rank_by_similarity(&proc_name, &proc_candidates);
    let proc_idx = select_with_create_new(&proc_ranked, &proc_name);

    match resolve_selection(&proc_name, &proc_ranked, proc_idx) {
        Resolution::Existing(p) => println!("[stub] Reusing existing procedure: {}", p.name()),
        Resolution::CreateNew(name) => {
            let technique_ref: String = Input::new()
            .with_prompt("Technique ref (Obsidian note link)")
            .interact_text()
            .unwrap();
            println!("[stub] Creating new procedure: {} (ref: {})", name, technique_ref);
        }
    }

    // --- Target item ---
    let item_name: String = Input::new().with_prompt("Target item name").interact_text().unwrap();
    let item_candidates: Vec<Component> = vec![]; // stub: no Item list yet
    let item_ranked = rank_by_similarity(&item_name, &item_candidates);
    let item_idx = select_with_create_new(&item_ranked, &item_name);
    
    match resolve_selection(&item_name, &item_ranked, item_idx) {
        Resolution::Existing(i) => println!("[stub] Reusing existing item: {}", i.name()),
        Resolution::CreateNew(name) => println!("[stub] Creating new item: {}", name),
    }
    println!("[stub] TARGETS relationship: {} -> {}", proc_name, item_name);

    // --- Components loop ---
    let components = list_all_components(graph).await; // real data, real fuzzy match
    loop {
        let keep_going = Confirm::new()
            .with_prompt("Add a USES component/tool?")
            .interact()
            .unwrap();
        if !keep_going {
            break;
        }

        let comp_name: String = Input::new().with_prompt("Component name").interact_text().unwrap();
        let comp_ranked = rank_by_similarity(&comp_name, &components);
        let comp_idx = select_with_create_new(&comp_ranked, &comp_name);

        match resolve_selection(&comp_name, &comp_ranked, comp_idx) {
            Resolution::Existing(c) => println!("[stub] Reusing existing component: {}", c.name),
            Resolution::CreateNew(name) => {
                let slug: String = Input::new()
                    .with_prompt("Slug for new component")
                    .interact_text()
                    .unwrap();
                println!("[stub] Creating new component: {} (slug: {})", name, slug);
            }
        }
        println!("[stub] USES relationship: {} -> {}", proc_name, comp_name);
    }

    println!("[stub] Flow complete for procedure '{}'.", proc_name);
}

/// Interactive flow for 'mark-restock'
/// TODO: Change matches to rank by similarity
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

/// Interactive flow for `mark-stocked` from the restock list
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

/// Interactive flow for `add-node`
/// TODO: Make labels global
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
/// TODO: Make labels global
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_component(name: &str) -> Component {
        Component { 
            id: "test-id".to_string(), 
            name: name.to_string(), 
            slug: "test-slug".to_string(), 
            needs_restock: false,
        }
    }

    //---------------Tests for Rank by Similarity----------------------

    #[test]
    fn exact_match_scores_highest() {
        let candidates = vec![
            make_component("Guitar Polish"),
            make_component("Bike Chain Lube"),
        ];

        let results = rank_by_similarity("Guitar Polish", &candidates);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0.name, "Guitar Polish");
        assert!(results[0].1 > 0.99);
    }

    #[test]
    fn typo_still_matches_above_threshold() {
        let candidates = vec![
            make_component("Guitar Polish"),
            make_component("Bike Chain Lube"),
        ];

        let results = rank_by_similarity("Gutiar Polish", &candidates);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0.name, "Guitar Polish");
        assert!(results[0].1 >= FUZZY_MATCH_THRESHOLD);
    }

    #[test]
    fn short_string_filtered_by_length_ratio_guard() {
        let candidates = vec![
            make_component("Guitar Polish"),
            make_component("Bike Chain Lube"),
        ];

        let results = rank_by_similarity("Oil", &candidates);

        assert!(results.is_empty());
    }

    //-------------------Tests for Resolve Selection-----------------------
    #[test]
    fn selecting_existing_index_resolves_to_that_component() {
        let candidates = vec![make_component("Guitar Polish"), make_component("Bike Chain Lube")];
        let ranked = rank_by_similarity("Guitar Polish", &candidates);

        let result = resolve_selection("Guitar Polish", &ranked, 0);

        match result {
            Resolution::Existing(c) => assert_eq!(c.name, "Guitar Polish"),
            Resolution::CreateNew(_) => panic!("expected Existing, got CreateNew"),
        }
    }

    #[test]
    fn selecting_past_ranked_list_creates_new() {
        let candidates = vec![make_component("Guitar Polish"), make_component("Bike Chain Lube")];
        let ranked = rank_by_similarity("Cotton Rag", &candidates);

        let result = resolve_selection("Cotton Rag", &ranked, ranked.len());

        match result {
            Resolution::CreateNew(name) => assert_eq!(name, "Cotton Rag"),
            Resolution::Existing(_) => panic!("expected CreateNew, got Existing"),
        }
    }
}