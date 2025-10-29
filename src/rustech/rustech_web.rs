use reqwest;
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::HashMap;

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Response {
    pub units: Vec<Unit>,
    pub _crumbs: Vec<Crumb>,
    pub _search: String,
}
#[derive(Deserialize, Debug, Default, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Crumb{
    pub _name: String,
    pub _value: String,
}
#[derive(Deserialize, Debug, Default, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Unit {
    pub id: u32,
    pub name: String,
    pub group_name: String,
    pub class: String,
    pub variant: Option<String>,
    pub tonnage: f32,
    #[serde(rename = "BattleValue")]
    pub default_battle_value: u32,
    pub current_battle_value: Option<u32>,
    pub technology: Technology,
    pub cost: u64,
    pub rules: String,
    #[serde(rename = "TROId")]
    pub tro_id: u32,
    #[serde(rename = "TRO")]
    pub tro: String,
    #[serde(rename = "RSId")]
    pub rs_id: u32,
    #[serde(rename = "RS")]
    pub rs: String,
    pub era_icon: String,
    pub date_introduced: String,
    pub era_id: u32,
    pub era_start: u32,
    pub image_url: String,
    pub is_featured: bool,
    pub is_published: bool,
    pub release: f32,
    #[serde(rename = "Type")]
    pub unit_type: UnitType,
    pub role: Role,
    #[serde(rename = "BFType")]
    pub bf_type: Option<String>,
    #[serde(rename = "BFSize")]
    pub bf_size: u32,
    #[serde(rename = "BFMove")]
    pub bf_move: String,
    #[serde(rename = "BFTMM")]
    pub bf_tmm: u32,
    #[serde(rename = "BFArmor")]
    pub bf_armor: u32,
    #[serde(rename = "BFStructure")]
    pub bf_structure: u32,
    #[serde(rename = "BFThreshold")]
    pub bf_threshold: u32,
    #[serde(rename = "BFDamageShort")]
    pub bf_damage_short: u32,
    #[serde(rename = "BFDamageShortMin")]
    pub bf_damage_short_min: bool,
    #[serde(rename = "BFDamageMedium")]
    pub bf_damage_medium: u32,
    #[serde(rename = "BFDamageMediumMin")]
    pub bf_damage_medium_min: bool,
    #[serde(rename = "BFDamageLong")]
    pub bf_damage_long: u32,
    #[serde(rename = "BFDamageLongMin")]
    pub bf_damage_long_min: bool,
    #[serde(rename = "BFDamageExtreme")]
    pub bf_damage_extreme: u32,
    #[serde(rename = "BFDamageExtemeMin")]
    pub bf_damage_exteme_min: bool,
    #[serde(rename = "BFOverheat")]
    pub bf_overheat: u32,
    #[serde(rename = "BFPointValue")]
    pub bf_point_value: u32,
    #[serde(rename = "BFAbilities")]
    pub bf_abilities: Option<String>,
    pub skill: u32,
    pub formated_tonnage: String,
    pub default_skills: Option<HashMap<String, u32>>,
    pub current_skills: Option<HashMap<String, u32>>,

}
#[derive(Deserialize, Debug, Default, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Technology{
    pub id: u32,
    pub name: String,
    pub image: Option<String>,
    pub sort_order: u32,
}
#[derive(Deserialize, Debug, Default, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UnitType{
    pub id: u32,
    pub name: String,
    pub image: Option<String>,
    pub sort_order: u32,
}
#[derive(Deserialize, Debug, Default, Clone, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Role{
    pub id: Option<u32>,
    pub name: Option<String>,
    pub image: Option<String>,
    pub sort_order: Option<u32>,
}
//#[derive(Debug, Default)]


pub fn retrieve_html(query: HashMap<String, Vec<String>>) -> Response {
    // https://masterunitlist.azurewebsites.net/Unit/QuickList?MinTons=40&MaxTons=55&Factions=29&Types=18&AvailableEras=14
    let result: String = reqwest::blocking::get(url_builder(query)).unwrap().text().unwrap();
    let response: Response = serde_json::from_str(&result).expect("something fucky happened with the json...",);
    return response;
}

pub fn url_builder(query: HashMap<String, Vec<String>>) ->String {
    let base_url: &str = "https://masterunitlist.azurewebsites.net/Unit/QuickList?";
    let mut query_string: String = "".to_string();
    let end_token: &str ="&";

    for (key, data) in query{
        let prefix: &str = match key.as_str() {
            "Name" => "Name=",
            "MinTons" => "MinTons=",
            "MaxTons" => "MaxTons=",
            "MinBV" => "MinBV=",
            "MaxBV" => "MaxBV=",
            "MinIntro" => "MinIntro=",
            "MaxIntro" => "MaxIntro=",
            "MinCost" => "MinCost=",
            "MaxCost" => "MaxCost=",
            "Factions" => "Factions=",
            "Types" => "Types=",
            "AvailableEras" => "AvailableEras=",
            "Eras" => "Eras=",
            "Rules" => "Rules=",
            "Technologies" => "Technologies=",
            "Roles" => "Roles=",
            "SubTypes" => "SubTypes=",
            _ => "",
        };
        let plinkoed: Vec<String> = plinko(key, data);
        for translated in plinkoed{
            query_string = format!("{}{}{}{}", query_string,prefix,translated,end_token);
        }
    }
    let url: String = base_url.to_string()+&query_string;
    //println!("{:#?}", url);
    return url
}

pub fn plinko(key: String, data: Vec<String>) -> Vec<String>{
    match key.as_str(){
        "Factions" => factions_to_values(data),
        "Types" => unit_types_to_values(data),
        "AvailableEras" => eras_to_values(data),
        "Eras" => eras_to_values(data),
        "Rules" => rules_to_values(data),
        "Technologies" => technology_to_values(data),
        "SubTypes" => sub_types_to_values(data),
        _ => data,
    }
}

pub fn factions_to_values(data: Vec<String>) -> Vec<String>{
    let mut output: Vec<String> = Vec::new();
    for d in data{
        let translated: &str = match d.as_str() {
            "Capellan Confederation" => "5",
            "ComStar" => "18",
            "Draconis Combine" => "27",
            "Federated Commonwealth" => "84",
            "Federated Suns" => "29",
            "Free Rasalhague Republic" => "28",
            "Free Worlds League" => "30",
            "Inner Sphere General" => "55",
            "Lyran Alliance" => "32",
            "Lyran Commonwealth" => "60",
            "Republic of the Sphere" => "41",
            "St. Ives Compact" => "83",
            "Tamar Pact" => "104",
            "Terran Hegemony" => "87",
            "Vesper Marches" => "105",
            "Word of Blake" => "48",
            _ => d.as_str()
        };
        output.push(translated.to_string());
    }
    return output;
}

pub fn eras_to_values(data: Vec<String>) -> Vec<String>{
    let mut output: Vec<String> = Vec::new();
    for d in data{
        let translated: &str = match d.as_str() {
            "Age of War" => "9",
            "Star League" => "10",
            "Early Succession War" => "11",
            "Late Succession War - LosTech" => "255",
            "Late Succession War - Renaissance" => "256",
            "Clan Invasion" => "13",
            "Civil War" => "247",
            "Jihad" => "14",
            "Early Republic" => "15",
            "Late Republic" => "254",
            "Dark Age" => "16",
            "ilClan" => "257",
            _ => d.as_str()
        };
        output.push(translated.to_string());
    }
    return output;
}

pub fn rules_to_values(data: Vec<String>) -> Vec<String>{
    let mut output: Vec<String> = Vec::new();
    for d in data{
        let translated: &str = match d.as_str() {
            "Introductory" => "55",
            "Standard" => "4",
            "Advanced" => "5",
            "Experimental" => "6",
            "Unknown" => "78",
            _ => d.as_str()
        };
        output.push(translated.to_string());
    }
    return output;
}

pub fn technology_to_values(data: Vec<String>) -> Vec<String>{
    let mut output: Vec<String> = Vec::new();
    for d in data{
        let translated: &str = match d.as_str() {
            "Inner Sphere" => "1",
            "Clan" => "2",
            "Mixed" => "3",
            "Primitive " => "57",
            _ => d.as_str()
        };
        output.push(translated.to_string());
    }
    return output;
}

pub fn unit_types_to_values(data: Vec<String>) -> Vec<String>{
    let mut output: Vec<String> = Vec::new();
    for d in data{
        let translated: &str = match d.as_str() {
            "BattleMech" => "",
            "Combat Vehicle" => "",
            "Aerospace" => "",
            "Infantry" => "",
            "IndustrialMech" => "",
            "Protomech" => "",
            "Support Vehicle" => "",
            "Advanced Aerospace" => "",
            "Advanced Support" => "",
            "Building" => "",
            "Unknown" => "",
            _ => d.as_str()
        };
        output.push(translated.to_string());
    }
    return output;
}

pub fn sub_types_to_values(data: Vec<String>) -> Vec<String>{
    let mut output: Vec<String> = Vec::new();
    for d in data{
        let translated: &str = match d.as_str() {
            "Aerospace Fighter" => "",
            "Airship" => "",
            "Battle Armor" => "",
            "BattleMech" => "",
            "Conventional Fighter" => "",
            "Conventional Infantry - Beast" => "",
            "Conventional Infantry - Foot" => "",
            "Conventional Infantry - Jump" => "",
            "Conventional Infantry - Motorized" => "",
            "Conventional Infantry - Mechanized (Hover)" => "",
            "Conventional Infantry - Mechanized (SCUBA)" => "",
            "Conventional Infantry - Mechanized (Tracked)" => "",
            "Conventional Infantry - Mechanized (VTOL)" => "",
            "Conventional Infantry - Mechanized (Wheeled)" => "",
            "DropShip" => "",
            "Fixed Wing" => "",
            "Fortress" => "",
            "Gun Emplacement" => "",
            "Hover" => "",
            "Hybrid" => "",
            "IndustrialMech" => "",
            "JumpShip" => "",
            "LAM" => "",
            "Large Naval" => "",
            "Mobile Structure" => "",
            "Naval" => "",
            "OmniFighter" => "",
            "OmniMech" => "",
            "OmniVehicle - Fixed Wing" => "",
            "OmniVehicle - Hover" => "",
            "OmniVehicle - Rail" => "",
            "OmniVehicle - Tracked" => "",
            "OmniVehicle - VTOL" => "",
            "OmniVehicle - Wheeled" => "",
            "ProtoMech" => "",
            "QuadVee" => "",
            "Rail" => "",
            "Satellite" => "",
            "Small Craft" => "",
            "Space Station" => "",
            "Standard Building" => "",
            "Submarine" => "",
            "Tracked" => "",
            "VTOL" => "",
            "Warship" => "",
            "Wheeled" => "",
            "WiGE" => "",
            _ => d.as_str()
        };
        output.push(translated.to_string());
    }
    return output;
}