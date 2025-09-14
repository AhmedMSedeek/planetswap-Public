use scrypto::prelude::*;
#[derive(ScryptoSbor)]
pub struct DEXOrganizerInitializationInput {
    
}
#[derive(ScryptoSbor)]
pub struct DEXOrganizerInitializationOutput {
    pub component: Global<crate::full_range_pool::full_range_pool::full_range_pool::DEXOrganizer>
}
#[derive(ScryptoSbor, Clone)]
pub struct Setting {
    pub key: String,
    pub value: String
}
#[derive(ScryptoSbor, Clone)]
pub struct Settings {
    pub items: Vec<Setting>
}
impl Settings {
    pub fn get_setting(&self, key: String) -> Option<Setting> {
        for i in 0..self.items.len() {
            if self.items[i].key == key {
                return Some(self.items[i].clone());
            }
        }
        return None;
    }
}
#[derive(ScryptoSbor)]
pub struct SetSettingsInput {
    pub settings: Settings
}
#[derive(ScryptoSbor)]
pub struct SetSettingsOutput {
    
}
#[derive(ScryptoSbor)]
pub struct GetSettingsInput {
    pub settings_keys: Vec<String>
}
#[derive(ScryptoSbor)]
pub struct GetSettingsOutput {
    pub settings: Settings
}
#[derive(ScryptoSbor)]
pub struct RemoveSettingsInput {
    pub settings_keys: Vec<String>
}
#[derive(ScryptoSbor)]
pub struct RemoveSettingsOutput {
    pub result: bool
}
#[derive(ScryptoSbor)]
pub struct GetAllSettingsInput {
    
}
#[derive(ScryptoSbor)]
pub struct GetAllSettingsOutput {
    pub settings: Settings
}