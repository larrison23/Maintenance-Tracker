# Maintenance Tracker

A minimalist system for tracking maintenance on the objects that matter — inspired by Bernard Moitessier's attentiveness to the boat and Robert Pirsig's Zen and the Art of Motorcycle Maintenance. This isn't a productivity tool; it's a way of staying in relationship with physical things (guitar, bike, cooking tools, cleaning equipment) rather than just checking boxes.
The core idea: cues live in the physical world, not in software. This backend exists to hold state that objects themselves can't — restock status, relationships between tools and procedures, kit contents — while the actual reminders to act come from the objects and kits sitting where the work happens.

## Why this exists

Most task trackers assume you need to be told what to do. This one assumes the opposite: you already know your guitar needs cleaning when you look at it, or your bike chain needs oil when it starts making noise. What's missing isn't reminders — it's:
- A record of how to do something you don't do often enough to remember (which cleaner, which technique)
- A way to know brake pads are overdue for replacement, which isn't visually obvious
- A restock list you can add to the instant you notice something's low, without digging out a notebook or app

## Graph schema
Four node types, three relationship types:
| Node | Represents |
| --- | --- |
| `Component` | A physical, restockable thing |
| `Procedure` | A documented process |
| `Kit` | A pre-gathered set of tools staged at point of use |
| `Item` | The object that is being worked on |

| Relationship | Meaning |
| --- | --- |
| `USES` | A Procedure uses a Component |
| `PART_OF` | A Component is part of a Kit |
| `TARGETS` | A Procedure targets something being maintained |

## Setup

Requires a running Neo4j instance (this project runs it on a Raspberry Pi on the home network) and Rust (cargo 1.98.0+).

1. Clone the repo and `cd` into it.
2. Create a `.env` file in the project root:

```
NEO4J_URI=bolt://<pi-address>:7687
NEO4J_USER=neo4j
NEO4J_PASSWORD=<your-password>
```
3. Build and run:
```
cargo run -- <command>
```

### Commands

| Command | Does |
| --- | --- |
| `add-node` | Interactively create a Component, Procedure, Kit or Item |
| `add-rel` | Interactively link two existing nodes with a USES or PART_OF relationship |
| `list-comp` | Print all Components and their current state |
| `list-restock` | Print everything currently flagged as needing restock |
| `mark-restock` | Flag a Component as needing restock |
| `mark-stocked` | Clear the restock flag on one or more Components |

Example:
```
cargo run -- mark-restock
> Component name: guitar polish
> Did you mean one of these? [Guitar Polish, None of these - create new component]
```