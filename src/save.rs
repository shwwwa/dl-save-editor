use core::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Save {
    pub daytime: Daytime,
    pub player: Player,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct IdItem {
    pub id: i32,
    pub value: i32,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Daytime {
    pub days_elapsed: i32,
    pub time_of_day: f64,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Buff {
    pub name: String,
    pub stacks: i32,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct TimedBuff {
    pub duration: f64,
    pub name: String,
    pub stacks: i32,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Ammo {
    pub items: Vec<IdItem>,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Attribute {
    pub color: String,
    pub unknown1: u32,
    pub unknown2: u32,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Item {
    pub ammo_id: i32,
    pub attributes: Attribute,
    pub condition: f64,
    pub craft_plan: String,
    pub id: i32,
    pub name: String,
    pub quantity: i32,

    // unknown, upgrade_sockets
    #[serde(default)]
    #[allow(dead_code)]
    extra_fields: serde_json::Value,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Inventory {
    pub ammo: Ammo,
    pub cash: i32,
    pub equipment_slots: Vec<Item>,
    pub items1: Vec<Item>,
    pub items2: Vec<Item>,
    pub items3: Vec<Item>,
    pub quick_slots: Vec<Item>,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Skill {
    pub name: String,

    #[serde(default)]
    #[allow(dead_code)]
    extra_fields: serde_json::Value,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Storage {
    pub ammo: Ammo,
    pub cash: i32,
    pub items1: Vec<Item>,
    pub items2: Vec<Item>,
    pub items3: Vec<Item>,
}

#[derive(Deserialize, Serialize, PartialEq, Clone, Debug, Default)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Player {
    pub buffs: Vec<Buff>,
    /** Unused. Was used in Dead Island 1/Riptide. Always equals 1. */
    pub fury: f64,
    pub health: f64,
    pub inventory: Inventory,
    pub skills: Vec<Skill>,
    pub storage: Storage,
    pub timed_buffs: Vec<TimedBuff>,
}

/** Rarity of the item. */
#[derive(Debug, PartialEq)]
pub enum Rarity {
    White,
    Green,
    Blue,
    Purple,
    Orange,
    /** For some reason, has yellow-ish color */
    Platinum,
}

impl FromStr for Rarity {
    type Err = ();

    fn from_str(input: &str) -> Result<Rarity, Self::Err> {
        match input {
            "white" => Ok(Rarity::White),
            "green" => Ok(Rarity::Green),
            "blue" => Ok(Rarity::Blue),
            "purple" => Ok(Rarity::Purple),
            "orange" => Ok(Rarity::Orange),
            "platinum" => Ok(Rarity::Platinum),
            /* shouldn't happen, left for un=safety so i can explore this theme further later */
            _ => Err(()),
        }
    }
}
