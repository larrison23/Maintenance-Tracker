use neo4rs::Row;

/// Physical, restockable thing
/// `slug` groups duplicate copies of the same real-world item
#[derive(Debug)]
pub struct Component {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub needs_restock: bool,
}

pub trait Named {
    fn name(&self) -> &str;
}

impl Named for Component {
    fn name(&self) -> &str {
        &self.name
    }
}

/// Maps a raw Neo4j row into `Component`.
pub fn row_to_component(row: &Row) -> Component {
    Component {
        id: row.get("id").unwrap(),
        name: row.get("name").unwrap(),
        slug: row.get("slug").unwrap(),
        needs_restock: row.get("needs_restock").unwrap(),
    }
}