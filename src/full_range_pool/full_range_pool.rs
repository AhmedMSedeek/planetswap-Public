use scrypto::prelude::*;
// use crate::custom_types::*;
// use crate::full_range_pool_logic::*;
use crate::shared::custom_types::*;
use crate::full_range_pool::custom_types::*;
use crate::full_range_pool::full_range_pool_logic::*;
// use crate::full_range_pool::index_pool_logic::*;
use crate::full_range_pool::shared_logic::*;
use crate::dex_organizer::custom_types::*;
use crate::treasury::custom_types::*;
// #[path = "../shared/shared_types.rs"] mod custom_types;
#[path = "../basic_data.rs"] mod basic_data;


#[blueprint]
#[events(PlanetSwapEvent)]
mod full_range_pool {
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_sim1nfzf2h73frult99zd060vfcml5kncq3mxpthusm9lkglvhsr0guahy");     // simulator
    const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_tdx_2_1n27zep64hxn9vk3305ss0l4h9flewrjwrt9p0ymxenftyvut2qp8yx");   // Stokenet
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!("resource_rdx1nt7gaavvst4z23xrutzqc6xtqttn59k86src9tkwgdd86shaw08hnp");      // mainnet
    // const PACKAGE_OWNER_BADGE_RESOURCE_MANAGER: ResourceManager = resource_manager!(PACKAGE_OWNER_BADGE);    // dynamic, not currently working
    
    extern_blueprint!(
        // "package_sim1pkwaf2l9zkmake5h924229n44wp5pgckmpn0lvtucwers56awywems",   // simulator
        "package_tdx_2_1phmf0997qya0utdpth9tde889m2pcke05fgwlgntpsuh4qkcgt7h2a",   // Stokenet
        // "package_rdx1p5pygs2cg5lmsgj0kuer2m2uezqzwxuxrlpwr54r9mdfv3h23vyy46",   // Mainnet
        DEXOrganizer {
            fn get_settings(&mut self, input: GetSettingsInput) -> GetSettingsOutput;
        }
    );
    extern_blueprint!(
        // "package_sim1pkwaf2l9zkmake5h924229n44wp5pgckmpn0lvtucwers56awywems",   // simulator
        "package_tdx_2_1phmf0997qya0utdpth9tde889m2pcke05fgwlgntpsuh4qkcgt7h2a",   // Stokenet
        // "package_rdx1p5pygs2cg5lmsgj0kuer2m2uezqzwxuxrlpwr54r9mdfv3h23vyy46",   // Mainnet
        Treasury {
            fn deposit(&mut self, input: DepositInput) -> DepositOutput;
        }
    );
    const DEX_ORGANIZER: Global<DEXOrganizer> = global_component!(
        DEXOrganizer,
        // "component_sim1crk8eum3xzpdfue4mzhknghvvz3hzxzsyf5w35clxghylek5x8vpnv"  // simulator
        "component_tdx_2_1cqspaaluus9uh96cwkxr5nc5t92jpqa7tjv8un9mrfmpy2fw7wv3cv"  // Stokenet
        // "component_rdx1cq92h5zuytd6ys7x7wpnqhqqtehaxgdjw3lrzawg22fyel0mgsk392"  // Mainnet
    );
    const TREASURY: Global<Treasury> = global_component!(
        Treasury,
        // "component_sim1cr484lp47ajdtmawgzmd8cu3h0jppkvtwsrq2cc9r5usfydcmtc840"  // simulator
        "component_tdx_2_1cz07mvc2ck9373mvj3xwnnr00rn2t92synv2gw445ryyf9l76zvvxz"  // Stokenet
        // "component_rdx1cr4f7ld70t5lnex98tzlvu8672hqm6avwg6de82wh9l93fca5lanh3"  // Mainnet
    );
    const DAPP_DEFINITION_ACCOUNT: Global<Account> = global_component!(
        Account,
        // "account_sim1c956qr3kxlgypxwst89j9yf24tjc7zxd4up38x37zr6q4jxdx9rhma"  // simulator
        "account_tdx_2_128ly7s6494uasmggf9rxy6th2e6zu53hj7p0uxgq2ucdmzf43gqkus"  // Stokenet
        // "account_rdx12xjdx9ntkjl60r7fuv9az8uzmad0d05mqmjstrpkpvtcew87crahw6"  // mainnet
    );
    const PACKAGE_OWNER_ACCOUNT: Global<Account> = global_component!(
        Account,
        // "account_sim1c83r6qw6jsqq2dw37l0uhf0ndp87qw27t6x8p53k0h3e2v2ea2mekw"  // simulator
        "account_tdx_2_12yhms993l4d8qayln97p6sv5xh74wekf2ex0kfpwywd48ytezyqym8"  // Stokenet
        // "account_rdx12ymzwyuw875d8p4h455fl6tpwv5r9p6xl4espsef5k76av3sx692dv"  // Mainnet
    );

    enable_package_royalties! {
        new => Usd(dec!(0.01));
        add_rule => Free;
        remove_rule => Free;
        add_liquidity_token => Free;
        remove_liquidity_token => Free;
        disable_liquidity_token => Free;
        enable_liquidity_token => Free;
        create_member_badge => Free;
        add_liquidity => Free;
        remove_liquidity => Free; 
        withdraw_collected_fees => Free; 
        withdraw_liquidity_mining_rewards => Free;
        withdraw_removed_tokens_liquidity => Free;
        withdraw_manager_collected_fees => Free;
        // withdraw_package_owner_collected_fees => Free;
        // withdraw_treasury_balance => Free;
        // swap => Usd(dec!(0.02));
        // swap => Usd(dec!(0.03));
        swap => Usd(dec!(0.04));
        pool_details => Free;
        assign_unassigned_amounts => Free;
    }
    enable_function_auth! {
        new => rule!(allow_all);
    }
    enable_method_auth! { 
        roles { 
            // pool_manager => updatable_by: [OWNER];
            // pool_member => updatable_by: [OWNER];
            pool_manager => updatable_by: [];
            pool_member => updatable_by: [];
        },
        methods { 
            add_rule => restrict_to: [pool_manager];
            remove_rule => restrict_to: [pool_manager];
            add_liquidity_token => restrict_to: [pool_manager];
            remove_liquidity_token => restrict_to: [pool_manager];
            disable_liquidity_token => restrict_to: [pool_manager];
            enable_liquidity_token => restrict_to: [pool_manager];
            create_member_badge => restrict_to: [pool_manager];
            add_liquidity => restrict_to: [pool_member];
            remove_liquidity => restrict_to: [pool_member]; 
            withdraw_collected_fees => restrict_to: [pool_member]; 
            withdraw_liquidity_mining_rewards => restrict_to: [pool_member];
            withdraw_removed_tokens_liquidity => restrict_to: [pool_member]; 
            withdraw_manager_collected_fees => restrict_to: [pool_manager];
            // withdraw_package_owner_collected_fees => restrict_to: [OWNER];
            // withdraw_treasury_balance => restrict_to: [OWNER];
            swap => PUBLIC;
            pool_details => PUBLIC;
            assign_unassigned_amounts => PUBLIC;
        }
    }

    struct FullRangePool {
        pub dapp_definition: ComponentAddress,
        pub component_address: ComponentAddress,
        pub name: String,
        pub pool_manager_badge_resource_manager: Option<ResourceManager>,
        pub pool_member_badge_resource_manager: Option<ResourceManager>,
        pub lp_badge_resource_manager: ResourceManager,
        pub liquidity_mining_token_resource_manager: ResourceManager,
        pub pool_type: PoolType,
        pub liquidity_type: PoolLiquidityType,
        pub lp_data: LPsInternalData,
        pub parts: Vec<PoolPart>,
        pub rules: Vec<PoolRule>,
        pub index_pool_options: Option<IndexPoolOptions>
    }

    impl FullRangePool {
        pub fn new(input: PoolInitializationInput) -> PoolInitializationOutput {
            let get_settings_input = GetSettingsInput {
                settings_keys: vec![
                    basic_data::SETTINGS_MAX_TOKENS_KEY.to_string(),
                    basic_data::SETTINGS_MAX_RULES_KEY.to_string(),
                    basic_data::SETTINGS_PACKAGE_OWNER_FEE_PERCENTAGE.to_string(),
                    basic_data::SETTINGS_TREASURY_FEE_PERCENTAGE.to_string()
                    // basic_data::SETTINGS_POOL_CREATION_FEE.to_string()
                ]
            };
            let settings_output = DEX_ORGANIZER.get_settings(get_settings_input);
            pool_creation_validations(&input, settings_output.settings.clone());
            // // // info!(""passed validations");
            let (address_reservation, component_address) = Runtime::allocate_component_address(FullRangePool::blueprint_id());
            let badges = create_pool_badges(&input, DAPP_DEFINITION_ACCOUNT.address(), component_address, PACKAGE_OWNER_BADGE_RESOURCE_MANAGER.address());
            let mut output = create_pool_component(input, badges, DAPP_DEFINITION_ACCOUNT.address(), component_address, settings_output.settings.clone());
            // output
            let instantiated_component = output.0;
            let pool_manager_access_rule = output.1.remove(0);
            let pool_member_access_rule = output.1.remove(0);
            let output_badges = output.2;

            let component = instantiated_component
                                .prepare_to_globalize(OwnerRole::Updatable(rule!(require(PACKAGE_OWNER_BADGE_RESOURCE_MANAGER.address()))))
                                .metadata(metadata! (
                                    roles {
                                        metadata_locker => OWNER;
                                        metadata_locker_updater => OWNER;
                                        metadata_setter => OWNER;
                                        metadata_setter_updater => OWNER;
                                    },
                                    init {
                                        "dapp_definition" => DAPP_DEFINITION_ACCOUNT.address(), updatable;
                                    }
                                ))
                                .roles(roles! (
                                        pool_manager => pool_manager_access_rule; 
                                        pool_member => pool_member_access_rule;
                                ))
                                .with_address(address_reservation)
                                .enable_component_royalties(component_royalties! {
                                    // The roles section is optional, if missing, all roles default to OWNER
                                    roles {
                                        royalty_setter => OWNER;
                                        royalty_setter_updater => OWNER;
                                        royalty_locker => OWNER;
                                        royalty_locker_updater => OWNER;
                                        royalty_claimer => OWNER;
                                        royalty_claimer_updater => OWNER;
                                    },
                                    init {
                                        add_rule => Free, updatable;
                                        remove_rule => Free, updatable;
                                        add_liquidity_token => Free, updatable;
                                        remove_liquidity_token => Free, updatable;
                                        disable_liquidity_token => Free, updatable;
                                        enable_liquidity_token => Free, updatable;
                                        create_member_badge => Free, updatable;
                                        add_liquidity => Free, updatable;
                                        remove_liquidity => Free, updatable; 
                                        withdraw_collected_fees => Free, updatable; 
                                        withdraw_liquidity_mining_rewards => Free, updatable;
                                        withdraw_removed_tokens_liquidity => Free, updatable; 
                                        withdraw_manager_collected_fees => Free, updatable;
                                        swap => Free, updatable;
                                        pool_details => Free, updatable;
                                        assign_unassigned_amounts => Free, updatable;
                                    }
                                })
                                .globalize();

            PoolInitializationOutput {
                component,
                badges: output_badges
            }
        }
        pub fn add_rule(&mut self, input: AddPoolRuleInput) -> AddPoolRuleOutput {
            let get_settings_input = GetSettingsInput {
                settings_keys: vec![
                    basic_data::SETTINGS_MAX_RULES_KEY.to_string()
                    ]
            };
            let settings_output = DEX_ORGANIZER.get_settings(get_settings_input);
            
            let max_rules = settings_output.settings.get_setting(basic_data::SETTINGS_MAX_RULES_KEY.to_string()).unwrap().value.parse::<usize>().unwrap();
            assert!(self.rules.len() + 1 <= max_rules, "pool can have at max {:?} rules!", max_rules);
    
            validate_rule(&input.rule, self.liquidity_type, None, Some(&self.parts));
            self.rules.push(input.rule);
            let output = AddPoolRuleOutput { };
            return output;
        }
        pub fn remove_rule(&mut self, input: RemovePoolRuleInput) -> RemovePoolRuleOutput {
            match &self.rules[input.rule_index] {
                PoolRule::FeeRule(fee_rule) => {
                    if fee_rule.collection_strategy == FeeRuleCollectionStrategy::AddToPackageOwnerFees {
                        panic!("cannon remove a fee rule with collection strategy of AddToPackageOwnerFees");
                    }
                    else if fee_rule.collection_strategy == FeeRuleCollectionStrategy::AddToTreasury {
                        panic!("cannon remove a fee rule with collection strategy of AddToTreasury");
                    }
                },
                PoolRule::Custom(_string_value) => {
                    // // info!(""for testing {}", string_value);
                    panic!("custom string rules are not yet supported");
                }
            }
            self.rules.remove(input.rule_index);
            let output = RemovePoolRuleOutput { };
            return output;
        }
        pub fn assign_unassigned_amounts(&mut self) {
            crate::full_range_pool::shared_logic::assign_unassigned_amounts(self);
        }
        pub fn add_liquidity(&mut self, input: AddLiquidityInput) -> AddLiquidityOutput {
            if input.existing_liquidity_badge.is_none() {
                let get_settings_input = GetSettingsInput {
                    settings_keys: vec![
                        basic_data::SETTINGS_MAX_LIQUIDITY_PROVIDERS_KEY.to_string()
                        ]
                };
                let settings_output = DEX_ORGANIZER.get_settings(get_settings_input);
                let max_liquidity_providers = settings_output.settings.get_setting(basic_data::SETTINGS_MAX_LIQUIDITY_PROVIDERS_KEY.to_string()).unwrap().value.parse::<usize>().unwrap();
                assert!(self.lp_data.liquidity_providers.len() + 1 <= max_liquidity_providers, "pool can have at max {:?} liquidity providers!", max_liquidity_providers);
            }
            validate_add_liquidity_input(self, &input);
            assign_unassigned_amounts(self);
            let output: AddLiquidityOutput;
            if self.pool_type == PoolType::FullRange {
                output = crate::full_range_pool::full_range_pool_logic::add_liquidity(self, input);
            }
            else {      // Index    // if self.pool_type == PoolType::Index {
                output = crate::full_range_pool::index_pool_logic::add_liquidity(self, input);
            }
            return output;
        }  
        pub fn remove_liquidity(&mut self, input: RemoveLiquidityInput) -> RemoveLiquidityOutput {
            validate_remove_liquidity_input(self, &input);
            assign_unassigned_amounts(self);
            let output: RemoveLiquidityOutput;
            if self.pool_type == PoolType::FullRange {
                output = crate::full_range_pool::full_range_pool_logic::remove_liquidity(self, input);
            }
            else {      // Index    // if self.pool_type == PoolType::Index {
                output = crate::full_range_pool::index_pool_logic::remove_liquidity(self, input);
            }
            return output;
        }
        pub fn add_liquidity_token(&mut self, input: AddLiquidityTokenInput) -> AddLiquidityTokenOutput {
            let get_settings_input = GetSettingsInput {
                settings_keys: vec![
                    basic_data::SETTINGS_MAX_TOKENS_KEY.to_string()
                    ]
            };
            let settings_output = DEX_ORGANIZER.get_settings(get_settings_input);
            let (current_liquidity_tokens_count, token_part_index) = validate_add_liquidity_token_input(self, &input, settings_output.settings.clone());
            let output: AddLiquidityTokenOutput;
            if self.pool_type == PoolType::FullRange {
                output = crate::full_range_pool::full_range_pool_logic::add_liquidity_token(self, input, current_liquidity_tokens_count, token_part_index);
            }
            else {      // Index    // if self.pool_type == PoolType::Index {
                output = crate::full_range_pool::index_pool_logic::add_liquidity_token(self, input, token_part_index);
            }
            return output;
        }
        pub fn remove_liquidity_token(&mut self, input: RemoveLiquidityTokenInput) -> RemoveLiquidityTokenOutput {
            let output: RemoveLiquidityTokenOutput;
            if self.pool_type == PoolType::FullRange {
                output = crate::full_range_pool::full_range_pool_logic::remove_liquidity_token(self, input);
            }
            else {     // Index    // if self.pool_type == PoolType::Index {
                // output = crate::full_range_pool::index_pool_logic::remove_liquidity_token(self, input);
                panic!("remove_liquidity_token method is not allowed for index pools, use disable token and withdraw token liquidity instead");
            }
            return output;
        }
        pub fn disable_liquidity_token(&mut self, input: DisableLiquidityTokenInput) -> DisableLiquidityTokenOutput {
            let output: DisableLiquidityTokenOutput;
            output = crate::full_range_pool::shared_logic::disable_liquidity_token(self, input);
            return output;
        }
        pub fn enable_liquidity_token(&mut self, input: EnableLiquidityTokenInput) -> EnableLiquidityTokenOutput {
            let output: EnableLiquidityTokenOutput;
            output = crate::full_range_pool::shared_logic::enable_liquidity_token(self, input);
            return output;
        }

        pub fn swap(&mut self, input: SwapInput) -> SwapOutput {
            let get_settings_input = GetSettingsInput {
                settings_keys: vec![
                    basic_data::SETTINGS_LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER_KEY.to_string()
                    ]
            };
            let settings_output = DEX_ORGANIZER.get_settings(get_settings_input);
            
            // info!("Initiating Swap");
            let output: (SwapOutput, Vec<Bucket>, Vec<Bucket>);
            output = crate::full_range_pool::shared_logic::swap(self, input, settings_output.settings);
            let (swap_output, treasury_tokens, package_owner_tokens) = (output.0, output.1, output.2);

            let treasury_deposit_input = DepositInput {
                tokens: treasury_tokens
            };
            TREASURY.deposit(treasury_deposit_input);
            
            PACKAGE_OWNER_ACCOUNT.try_deposit_batch_or_abort(package_owner_tokens, None);
            return swap_output;
        }
        

       
        pub fn create_member_badge(&mut self, _input: CreateMemberBadgeInput) -> CreateMemberBadgeOutput {
            let get_settings_input = GetSettingsInput {
                settings_keys: vec![
                    basic_data::SETTINGS_MAX_LIQUIDITY_PROVIDERS_KEY.to_string()
                    ]
            };
            let settings_output = DEX_ORGANIZER.get_settings(get_settings_input);
            let max_liquidity_providers = settings_output.settings.get_setting(basic_data::SETTINGS_MAX_LIQUIDITY_PROVIDERS_KEY.to_string()).unwrap().value.parse::<Decimal>().unwrap();
            assert!(self.pool_member_badge_resource_manager.unwrap().total_supply().unwrap() + 1 <= max_liquidity_providers, "pool can have at max {:?} liquidity providers!", max_liquidity_providers);
            
            let member_badge_data = PoolMemberBadgeData {
                pool_component_address: self.component_address
            };
            let badge = self.pool_member_badge_resource_manager.unwrap().mint_ruid_non_fungible(member_badge_data);
            CreateMemberBadgeOutput {
                member_badge: badge
            }
        }
        pub fn withdraw_collected_fees(&mut self, input: WithdrawFeesInput) -> WithdrawFeesOutput {
            let output = crate::full_range_pool::full_range_pool_logic::withdraw_collected_fees(self, input);
            return output;
        }
        pub fn withdraw_removed_tokens_liquidity(&mut self, input: WithdrawRemovedTokensLiquidityInput) -> WithdrawRemovedTokensLiquidityOutput {
            let output = crate::full_range_pool::full_range_pool_logic::withdraw_removed_tokens_liquidity(self, input);
            return output;
        }
        pub fn withdraw_liquidity_mining_rewards(&mut self, input: WithdrawLiquidityMiningRewardsInput) -> WithdrawLiquidityMiningRewardsOutput {
            let output = crate::full_range_pool::full_range_pool_logic::withdraw_liquidity_mining_rewards(self, input);
            return output;
        }
        pub fn withdraw_manager_collected_fees(&mut self, input: WithdrawManagerFeesInput) -> WithdrawManagerFeesOutput {
            let output = crate::full_range_pool::full_range_pool_logic::withdraw_manager_collected_fees(self, input);
            return output;
        }
        // pub fn withdraw_package_owner_collected_fees(&mut self, input: WithdrawPackageOwnerFeesInput) -> WithdrawPackageOwnerFeesOutput {
        //     let output = crate::full_range_pool::full_range_pool_logic::withdraw_package_owner_collected_fees(self, input);
        //     return output;
        // }
        // pub fn withdraw_treasury_balance(&mut self, input: WithdrawTreasuryBalanceInput) -> WithdrawTreasuryBalanceOutput {
        //     let output = crate::full_range_pool::full_range_pool_logic::withdraw_treasury_balance(self, input);
        //     return output;
        // }
        pub fn pool_details(&mut self) {
            info!("component_address: {:?}", Runtime::bech32_encode_address(self.component_address));
            info!("name: {:?}", self.name);
            if self.pool_manager_badge_resource_manager.is_none() {
                info!("pool_manager_badge_resource_manager token address: {:?}", self.pool_manager_badge_resource_manager);
            }
            else {
                info!("pool_manager_badge_resource_manager token address: {:?}", Runtime::bech32_encode_address(self.pool_manager_badge_resource_manager.unwrap().address()));
            }
            if self.pool_member_badge_resource_manager.is_none() {
                info!("pool_member_badge_resource_manager token address: {:?}", self.pool_member_badge_resource_manager);
            }
            else {
                info!("pool_member_badge_resource_manager token address: {:?}", Runtime::bech32_encode_address(self.pool_member_badge_resource_manager.unwrap().address()));
            }
            info!("liquidity_mining_token_resource_manager token address: {:?}", Runtime::bech32_encode_address(self.liquidity_mining_token_resource_manager.address()));
            info!("pool_type: {:?}", self.pool_type);
            info!("liquidity_type: {:?}", self.liquidity_type);
            for i in 0..self.lp_data.liquidity_providers.len() {
                let _lp_badge_data = self.lp_badge_resource_manager.get_non_fungible_data::<LPBadgeData>(&self.lp_data.liquidity_providers[i]);
                for _z in 0.._lp_badge_data.lp_data.len() {
                    if _lp_badge_data.lp_data[_z].resource_address.is_none() {
                        info!("lp_data::liquidity_providers[{:?}] : {:?} - ResourceAddress: {:?} - lp_amount: {:?}", i, self.lp_data.liquidity_providers[i], _lp_badge_data.lp_data[_z].resource_address, _lp_badge_data.lp_data[_z].lp_amount);
                    }
                    else {
                        info!("lp_data::liquidity_providers[{:?}] : {:?} - ResourceAddress: {:?} - lp_amount: {:?}", i, self.lp_data.liquidity_providers[i], Runtime::bech32_encode_address(_lp_badge_data.lp_data[_z].resource_address.unwrap()), _lp_badge_data.lp_data[_z].lp_amount);
                    }
                }
                // info!("lp_data::liquidity_providers[{:?}] : {:?} - total lp_amount: {:?}", i, self.lp_data.liquidity_providers[i], get_lp_data_total_lp_amount(_lp_badge_data.lp_data));
            }
            for i in 0..self.lp_data.liquidity_providers.len() {
                let due_amounts = self.lp_data.liquidity_providers_due_amounts.get_mut(&self.lp_data.liquidity_providers[i]);
                if due_amounts.is_some() {
                    let due_amounts_unwrapped = due_amounts.unwrap();
                    for _x in 0..due_amounts_unwrapped.len() {
                        info!("lp_data::liquidity_providers_due_amounts[{:?}][{:?}]: due_amount_type: {:?}, resource_address: {:?}, amount: {:?}", self.lp_data.liquidity_providers[i], _x, due_amounts_unwrapped[_x].due_amount_type, Runtime::bech32_encode_address(due_amounts_unwrapped[_x].resource_address), due_amounts_unwrapped[_x].amount);
                    }
                }
            }
            info!("lp_data::total_lp_amount : {:?}", self.lp_data.total_lp_amount);
            for _i in 0..self.parts.len() {
                info!("parts[{:?}].part_type: {:?} .vault: {:?} - Amount: {:?} .assigned_amount: {:?} .liquidity_weight: {:?} .liquidity_enabled: {:?}", _i, self.parts[_i].part_type, Runtime::bech32_encode_address(self.parts[_i].vault.resource_address()), self.parts[_i].vault.amount(), self.parts[_i].assigned_amount, self.parts[_i].liquidity_weight, self.parts[_i].liquidity_enabled);
            }
            for i in 0..self.rules.len() {
                match self.rules[i] {
                    PoolRule::FeeRule(fee_rule) => {
                        if fee_rule.resource_address.is_none() {
                            info!("rules[{:?}].type: {:?} .rule_type: {:?} .value: {:?} .resource_address: {:?} .collection_strategy: {:?}", i, "FeeRule", fee_rule.rule_type, fee_rule.value, fee_rule.resource_address, fee_rule.collection_strategy);
                        }
                        else {
                            info!("rules[{:?}].type: {:?} .rule_type: {:?} .value: {:?} .resource_address: {:?} .collection_strategy: {:?}", i, "FeeRule", fee_rule.rule_type, fee_rule.value, Runtime::bech32_encode_address(fee_rule.resource_address.unwrap()), fee_rule.collection_strategy);
                        }
                    },
                    _ => { }
                }
            }
            if self.index_pool_options.is_some() {
                info!("index_pool_options.enable_weights_changing: {:?}", self.index_pool_options.unwrap().enable_weights_changing);
            }
        }

    }
}


