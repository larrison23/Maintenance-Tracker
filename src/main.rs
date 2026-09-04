mod db;
mod models;
mod commands;

use neo4rs::Graph;
use tokio::time::{timeout, Duration};
use std::env;

use crate::commands::{
    add_node_interactive, add_relationship_interactive, create_procedure_interactive, mark_stocked_interactive, restock_by_name_interactive};
use crate::db::{list_all_components, list_restock_components};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let uri = std::env::var("NEO4J_URI").unwrap();
    let user = std::env::var("NEO4J_USER").unwrap();
    let password = std::env::var("NEO4J_PASSWORD").unwrap();

    // 5s cap so the CLI fails fast
    let graph = match timeout(Duration::from_secs(5), Graph::new(&uri, &user, &password)).await{
        Ok(Ok(g)) => g,
        Ok(Err(e)) => {
            println!("Connection failed: {}", e);
            return;
        }
        Err(_) => {
            println!("Connection timed out after 5 seconds — is the Pi reachable?");
            return;
        }
    };

    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        // Adds a node from a list of types
        Some("add-node") => {
            add_node_interactive(&graph).await;
        }
        // Adds a relationship between two existing nodes
        Some("add-rel") => {
            add_relationship_interactive(&graph).await;
        }
        // Adds a procedure flow
        Some ("create-proc") => {
            create_procedure_interactive(&graph).await;
        }
        // Returns a list of all components
        Some("list-comp") => {
            let components = list_all_components(&graph).await;
            println!("{:#?}", components);
        }
        // Returns a list of components with restock == true
        Some("list-restock") => {
            let components = list_restock_components(&graph).await;
            if components.is_empty() {
                println!("Nothing needs restocking.");
            } else {
                println!("Restock list:");
                for c in &components {
                    println!("- {}", c.name);
                }
            }
        }
        // Marks an existing or new node as restock == true
        Some("mark-restock") => {
            restock_by_name_interactive(&graph).await;
        }
        // Selects items from restock list to set restock == false
        Some("mark-stocked") => {
            mark_stocked_interactive(&graph).await;
        }
        _ => {
            println!("Usage: cargo run -- <add-node|add-rel|create-proc|list-comp|list-restock|mark-restock|mark-stocked>");
        }
    }
}
