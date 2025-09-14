use scrypto::prelude::*;
use crate::dex_organizer::custom_types::*;
use crate::shared::custom_types::*;
use crate::full_range_pool::custom_types::*;
use crate::full_range_pool::shared_logic::*;
// use crate::full_range_pool::full_range_pool::full_range_pool::*;

#[path = "../basic_data.rs"] mod basic_data;

use crate::full_range_pool::full_range_pool::full_range_pool::FullRangePool;



pub fn create_pool_badges(input: &PoolInitializationInput, dapp_definition_address: ComponentAddress, component_address: ComponentAddress, package_owner_badge_address: ResourceAddress) ->
    (
        ResourceManager,                // lp resource manager
        Bucket,                         // lp_badge
        ResourceManager,                // liquidity mining token resource manager

        // if private pool, these will be filled, else, these will be empty
        Vec<ResourceManager>,           // private pool badges' resource managers: 0: pool manager resource manager, 1: pool member resource manager
        Vec<Bucket>                     // private pool badges: 0: pool manager badge, 1: pool member badge
    )
{
    let mut private_pool_badges_resource_managers: Vec<ResourceManager> = vec![];
    let mut private_pool_badges: Vec<Bucket> = vec![];

    let liquidity_amounts: Vec<(ResourceAddress, Decimal, Option<Decimal>)> = input.initial_liquidity.iter().map(|item|(item.tokens.resource_address(), item.tokens.amount(), item.weight)).collect();
    let lp_data = calculate_lp_amount_from_liquidity(input.pool_type, liquidity_amounts);

    let lp_badge_data = LPBadgeData {
        pool_component_address: component_address,
        // lp_amount: input.initial_liquidity[0].amount()
        lp_data: lp_data
    };

    let lp_badge = ResourceBuilder::new_ruid_non_fungible::<LPBadgeData>(OwnerRole::Updatable(rule!(require(package_owner_badge_address))))
        .metadata(metadata! (
            roles {
                metadata_locker => OWNER;
                metadata_locker_updater => OWNER;
                // metadata_setter => rule!(require(global_caller(component_address)));
                metadata_setter => OWNER;
                metadata_setter_updater => OWNER;
            },
            init {
                "component_address" => component_address, updatable;
                "name" => "PlanetSwap::Pool::{} LP Badge".replace("{}", &input.pool_name), updatable;
                "description" => "Liquidity provider badge represents how much liquidity the holder owns from the pool {}".replace("{}", &input.pool_name), updatable;
                "tags" => vec!["Planet", "Badge", "Liquidity Provider"], updatable;
                "symbol" => "PLANET_LP", updatable;
                "icon_url" => Url::of("https://www.radixplanet.com/dex/images/liquidityprovidertoken.png"), updatable;
                "info_url" => Url::of("https://www.radixplanet.com/dex/token/details/liquidityprovider"), updatable;
                "dapp_definitions" => vec![dapp_definition_address], updatable;
            }
        ))
        .mint_roles(mint_roles! (
            minter => rule!(require(global_caller(component_address)));
            minter_updater => rule!(deny_all);
        ))
        .burn_roles(burn_roles! (
            burner => rule!(require(global_caller(component_address)));
            burner_updater => rule!(deny_all);
        ))
        .withdraw_roles(withdraw_roles! (
            withdrawer => rule!(allow_all);
            withdrawer_updater => rule!(deny_all);
        ))
        .deposit_roles(deposit_roles! (
            depositor => rule!(allow_all);
            depositor_updater => rule!(deny_all);
        ))
        .recall_roles(recall_roles! (
           recaller => rule!(deny_all);
           recaller_updater => rule!(deny_all);
        ))
        .freeze_roles(freeze_roles! (
           freezer => rule!(deny_all);
           freezer_updater => rule!(deny_all);
        ))
        .non_fungible_data_update_roles(non_fungible_data_update_roles! (
            non_fungible_data_updater => rule!(require(global_caller(component_address)));
            non_fungible_data_updater_updater => rule!(deny_all);
        ))
        .mint_initial_supply(vec![lp_badge_data]);

    let lp_badge_resource_manager = lp_badge.resource_manager();

    let liquidity_mining_token_resource_manager = ResourceBuilder::new_fungible(OwnerRole::Updatable(rule!(require(package_owner_badge_address))))
        .metadata(metadata!(
            roles {
                metadata_locker => OWNER;
                metadata_locker_updater => OWNER;
                // metadata_setter => rule!(require(global_caller(component_address)));
                metadata_setter => OWNER;
                metadata_setter_updater => OWNER;
            },
            init {
                "component_address" => component_address, updatable;
                "name" => "PlanetSwap::Pool::{} Liquidity Mining Token".replace("{}", &input.pool_name), updatable;
                "description" => "Liquidity mining token represents how much participation the holder has on the pool {}".replace("{}", &input.pool_name), updatable;
                "tags" => vec!["Planet", "Liquidity Mining"], updatable;
                "symbol" => "PLANET_LM", updatable;
                "icon_url" => Url::of("https://www.radixplanet.com/dex/images/liquidityminingtoken.png"), updatable;
                "info_url" => Url::of("https://www.radixplanet.com/dex/token/details/liquiditymining"), updatable;
                "dapp_definitions" => vec![dapp_definition_address], updatable;
            }
        ))
        .divisibility(DIVISIBILITY_MAXIMUM)
        .mint_roles(mint_roles! (
            minter => rule!(require(global_caller(component_address)));
            minter_updater => rule!(deny_all);
        ))
        .burn_roles(burn_roles! (
            burner => rule!(allow_all);
            burner_updater => OWNER;
        ))
        .withdraw_roles(withdraw_roles! (
            withdrawer => rule!(allow_all);
            withdrawer_updater => rule!(deny_all);
        ))
        .deposit_roles(deposit_roles! (
            depositor => rule!(allow_all);
            depositor_updater => rule!(deny_all);
        ))
        .recall_roles(recall_roles! (
           recaller => rule!(deny_all);
           recaller_updater => rule!(deny_all);
        ))
        .freeze_roles(freeze_roles! (
           freezer => rule!(deny_all);
           freezer_updater => rule!(deny_all);
        ))
        .create_with_no_initial_supply();

    if input.liquidity_type == PoolLiquidityType::Private {
        let manager_badge_data = PoolManagerBadgeData {
            pool_component_address: component_address
        };

        //let manager_badge = ResourceBuilder::new_fungible(OwnerRole::None)
        let manager_badge = ResourceBuilder::new_ruid_non_fungible::<PoolManagerBadgeData>(OwnerRole::Updatable(rule!(require(package_owner_badge_address))))
            .metadata(metadata! (
                roles {
                    metadata_locker => OWNER;
                    metadata_locker_updater => OWNER;
                    // metadata_setter => rule!(require(global_caller(component_address)));
                    metadata_setter => OWNER;
                    metadata_setter_updater => OWNER;
                },
                init {
                    "component_address" => component_address, updatable;
                    "name" => "PlanetSwap::Pool::{} Manager".replace("{}", &input.pool_name), updatable;
                    "description" => "Pool manager badge represents that the holder is the manager of the pool {}".replace("{}", &input.pool_name), updatable;
                    "tags" => vec!["Planet", "Badge", "Liquidity Pool Manager"], updatable;
                    "symbol" => "PLANET_MAN", updatable;
                    "icon_url" => Url::of("https://www.radixplanet.com/dex/images/poolmanagertoken.png"), updatable;
                    "info_url" => Url::of("https://www.radixplanet.com/dex/token/details/poolmanager"), updatable;
                    "dapp_definitions" => vec![dapp_definition_address], updatable;
                }
            ))
            .mint_roles(mint_roles! (
                minter => rule!(require(global_caller(component_address)));
                minter_updater => rule!(deny_all);
            ))
            .burn_roles(burn_roles! (
                burner => rule!(require(global_caller(component_address)));
                burner_updater => rule!(deny_all);
            ))
            .withdraw_roles(withdraw_roles! (
                withdrawer => rule!(allow_all);
                withdrawer_updater => rule!(deny_all);
            ))
            .deposit_roles(deposit_roles! (
                depositor => rule!(allow_all);
                depositor_updater => rule!(deny_all);
            ))
            .recall_roles(recall_roles! (
               recaller => rule!(deny_all);
               recaller_updater => rule!(deny_all);
            ))
            .freeze_roles(freeze_roles! (
               freezer => rule!(deny_all);
               freezer_updater => rule!(deny_all);
            ))
            .non_fungible_data_update_roles(non_fungible_data_update_roles! (
                non_fungible_data_updater => rule!(require(global_caller(component_address)));
                non_fungible_data_updater_updater => rule!(deny_all);
            ))
            .mint_initial_supply(vec![manager_badge_data]);
        
        let member_badge_data = PoolMemberBadgeData {
            pool_component_address: component_address
        };

        //let member_badge = ResourceBuilder::new_fungible(OwnerRole::None)
        let member_badge = ResourceBuilder::new_ruid_non_fungible::<PoolMemberBadgeData>(OwnerRole::Updatable(rule!(require(package_owner_badge_address))))
        .metadata(metadata! (
            roles {
                metadata_locker => OWNER;
                metadata_locker_updater => OWNER;
                // metadata_setter => rule!(require(global_caller(component_address)));
                metadata_setter => OWNER;
                metadata_setter_updater => OWNER;
            },
            init {
                "component_address" => component_address, updatable;
                "name" => "PlanetSwap::Pool::{} Member".replace("{}", &input.pool_name), updatable;
                "description" => "Pool member badge represents that the holder is a member of the pool {}".replace("{}", &input.pool_name), updatable;
                "tags" => vec!["Planet", "Badge", "Liquidity Pool Member"], updatable;
                "symbol" => "PLANET_MEM", updatable;
                "icon_url" => Url::of("https://www.radixplanet.com/dex/images/poolmembertoken.png"), updatable;
                "info_url" => Url::of("https://www.radixplanet.com/dex/token/details/poolmember"), updatable;
                "dapp_definitions" => vec![dapp_definition_address], updatable;
            }
        ))
        .mint_roles(mint_roles! (
            minter => rule!(require(global_caller(component_address)));
            minter_updater => rule!(deny_all);
        ))
        .burn_roles(burn_roles! (
            burner => rule!(require(global_caller(component_address)));
            burner_updater => rule!(deny_all);
        ))
        .withdraw_roles(withdraw_roles! (
            withdrawer => rule!(allow_all);
            withdrawer_updater => rule!(deny_all);
        ))
        .deposit_roles(deposit_roles! (
            depositor => rule!(allow_all);
            depositor_updater => rule!(deny_all);
        ))
        .recall_roles(recall_roles! (
           recaller => rule!(deny_all);
           recaller_updater => rule!(deny_all);
        ))
        .freeze_roles(freeze_roles! (
           freezer => rule!(deny_all);
           freezer_updater => rule!(deny_all);
        ))
        .non_fungible_data_update_roles(non_fungible_data_update_roles! (
            non_fungible_data_updater => rule!(require(global_caller(component_address)));
            non_fungible_data_updater_updater => rule!(deny_all);
        ))
        .mint_initial_supply(vec![member_badge_data]);

        let manager_badge_resource_manager = manager_badge.resource_manager();
        let member_badge_resource_manager = member_badge.resource_manager();

        private_pool_badges_resource_managers.push(manager_badge_resource_manager);
        private_pool_badges_resource_managers.push(member_badge_resource_manager);
        private_pool_badges.push(manager_badge.into());
        private_pool_badges.push(member_badge.into());
    }

    (
        lp_badge_resource_manager,
        lp_badge.into(),
        liquidity_mining_token_resource_manager,
        private_pool_badges_resource_managers,
        private_pool_badges
    )
}
pub fn create_pool_component (
                mut input: PoolInitializationInput,
                mut badges: (ResourceManager, Bucket, ResourceManager, Vec<ResourceManager>, Vec<Bucket>),
                dapp_definition_address: ComponentAddress,
                component_address: ComponentAddress,                  // reserved address of the component
                settings: Settings
            )
            ->
            (
                Owned<FullRangePool>          // ready to be globalized component
                , Vec<AccessRule>                   // roles' access rules
                , Vec<Bucket>                       // output_badges
            )
        {
    
    let package_owner_fee_percentage = settings.get_setting(basic_data::SETTINGS_PACKAGE_OWNER_FEE_PERCENTAGE.to_string()).unwrap().value.parse::<Decimal>().unwrap();
    let treassury_fee_percentage = settings.get_setting(basic_data::SETTINGS_TREASURY_FEE_PERCENTAGE.to_string()).unwrap().value.parse::<Decimal>().unwrap();

    // info!("package_owner_fee_percentage: {:?}", package_owner_fee_percentage);
    // info!("treassury_fee_percentage: {:?}", treassury_fee_percentage);
    
    //let internal_admin_badge = badges.0.remove(0);
    let lp_badge_resource_manager = badges.0;
    let lp_badge = badges.1;
    let liquidity_mining_token_resource_manager = badges.2;

    let lp_badge_data: LPBadgeData = lp_badge.as_non_fungible().non_fungible().data();

    let total_lp_amount = get_lp_data_total_lp_amount(lp_badge_data.lp_data);
    let mut lp_data = LPsInternalData{
        liquidity_providers: vec![],
        liquidity_providers_due_amounts:  KeyValueStore::new(),
        total_lp_amount: total_lp_amount
    };
    lp_data.liquidity_providers.push(lp_badge.as_non_fungible().non_fungible_local_id());

    let mut output_badges: Vec<Bucket> = vec![];
    output_badges.push(lp_badge);

    let mut pool_parts: Vec<PoolPart> = vec![];
    for _x in 0..input.initial_liquidity.len() {
        let liquidity_item = input.initial_liquidity.remove(0);
        let new_part: PoolPart = PoolPart {
            part_type: PoolPartType::Liquidity,
            vault: Vault::with_bucket(liquidity_item.tokens),
            liquidity_enabled: Some(true),
            liquidity_weight: liquidity_item.weight,
            // liquidity_target_weight: liquidity_item.weight,
            assigned_amount: None
        };
        pool_parts.push(new_part);
    }

    let mut pool_manager_badge_resource_manager: Option<ResourceManager> = None;
    let mut pool_member_badge_resource_manager: Option<ResourceManager> = None;

    let pool_manager_access_rule: AccessRule;
    let pool_member_access_rule: AccessRule;

    if input.liquidity_type == PoolLiquidityType::Public {
        pool_manager_access_rule = rule!(deny_all);
        pool_member_access_rule = rule!(allow_all);
    }
    else {
        let pool_manager_badge_manager = badges.3.remove(0);
        pool_manager_badge_resource_manager = Some(pool_manager_badge_manager);
        let pool_member_badge_manager = badges.3.remove(0);
        pool_member_badge_resource_manager = Some(pool_member_badge_manager);

        let pool_manager_badge = badges.4.remove(0);
        let pool_member_badge = badges.4.remove(0);

        pool_manager_access_rule = rule!(require(pool_manager_badge.resource_address()));
        pool_member_access_rule = rule!(require(pool_member_badge.resource_address()));
        
        output_badges.push(pool_manager_badge);
        output_badges.push(pool_member_badge);
    }

    let mut component = FullRangePool {
        dapp_definition: dapp_definition_address,
        component_address: component_address,
        name: input.pool_name,
        pool_manager_badge_resource_manager: pool_manager_badge_resource_manager,
        pool_member_badge_resource_manager : pool_member_badge_resource_manager,
        lp_badge_resource_manager: lp_badge_resource_manager,
        liquidity_mining_token_resource_manager: liquidity_mining_token_resource_manager,
        pool_type: input.pool_type,
        liquidity_type: input.liquidity_type,
        parts: pool_parts,
        rules: input.rules,
        lp_data: lp_data,
        index_pool_options: input.index_pool_options
    };

    // add package owner rule
    let package_owner_rule = FeeRule{
        rule_type: FeeRuleType::Percentage,
        value: package_owner_fee_percentage,
        resource_address: None,
        collection_strategy: FeeRuleCollectionStrategy::AddToPackageOwnerFees
    };
    component.rules.push(PoolRule::FeeRule(package_owner_rule));

    // add treasury rule
    let treasury_rule = FeeRule{
        rule_type: FeeRuleType::Percentage,
        value: treassury_fee_percentage,
        resource_address: None,
        collection_strategy: FeeRuleCollectionStrategy::AddToTreasury
    };
    component.rules.push(PoolRule::FeeRule(treasury_rule));

    // we can't create the component itself in this method as it has access restrictions, so we return the necessary data to the main - inside bluebrint - method that will continue the creation process
    let instantiated_component = component
                                   .instantiate();
    (
        instantiated_component,
        vec![pool_manager_access_rule, pool_member_access_rule],
        output_badges
    )
}
pub fn out_given_in(in_token_balance: Decimal, out_token_balance: Decimal, in_token_amount: Decimal) -> Decimal {
    let current_product = in_token_balance * out_token_balance;
    let input_token_pool_new_amount = in_token_balance + in_token_amount;
    let output_token_pool_new_amount = current_product / input_token_pool_new_amount;
    // // // info!("output token pool new amount: {}", output_token_pool_new_amount);
    let output_return_amount = out_token_balance - output_token_pool_new_amount;
    return output_return_amount;
}
pub fn in_given_out(in_token_balance: Decimal, out_token_balance: Decimal, out_token_amount: Decimal) -> Decimal {
    let current_product = in_token_balance * out_token_balance;
    let output_token_pool_new_amount = out_token_balance - out_token_amount;
    // info!("output token pool new amount {}", output_token_pool_new_amount);
    let input_token_pool_new_amount = current_product / output_token_pool_new_amount;
    // info!("input token pool new amount {}", input_token_pool_new_amount);
    let input_token_required_amount = input_token_pool_new_amount - in_token_balance;
    return input_token_required_amount;
    
}
// pub fn swap(pool: &mut FullRangePool, input: SwapInput, settings: Settings) ->
//     (
//         SwapOutput,      // swap output
//         Vec<Bucket>,      // treasury tokens
//         Vec<Bucket>         // package owner tokens
//     )
// {          
//     let liquidity_mining_rewards_liquidity_providers_multiplier = settings.get_setting(basic_data::SETTINGS_LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER_KEY.to_string()).unwrap().value.parse::<usize>().unwrap();
    
//     let initial_result = swap_initial_assertions(pool, input);
//     // info!("initial assertions passed!");

//     let mut input = initial_result.0;
//     let mut swap_tokens = initial_result.1;
//     let input_pool_part_index = initial_result.2;
//     let output_pool_part_index = initial_result.3;

//     let mut output = SwapOutput { tokens: Vec::new() };
//     let mut fees_to_collect: Vec<(FeeRule, Bucket)>;
//     let liquidity_mining_token_amount:Decimal;
    
//     let current_product = pool.parts[input_pool_part_index].vault.amount() * pool.parts[output_pool_part_index].vault.amount();
//     // info!("current product: {}", current_product);
    
//     if input.required_output.exact_amount.is_none() {
//         // // // info!("no exact output amount provided, swapping full amount of {}", swap_tokens.tokens.amount());
//         let values_after_fees = deduct_fees(&pool, swap_tokens, input, None);
//         swap_tokens = values_after_fees.0;
//         input = values_after_fees.1;
//         fees_to_collect = values_after_fees.2;
//         let input_tokens_amount = swap_tokens.tokens.amount();
//         // // // info!("net amount to swap after deducting fees {}", swap_tokens.tokens.amount());
//         let input_token_pool_new_amount = pool.parts[input_pool_part_index].vault.amount() + swap_tokens.tokens.amount();
//         // // // info!("input token pool new amount: {}", input_token_pool_new_amount);
//         let output_token_pool_new_amount = current_product / input_token_pool_new_amount;
//         // // // info!("output token pool new amount: {}", output_token_pool_new_amount);
//         let mut output_return_amount = pool.parts[output_pool_part_index].vault.amount() - output_token_pool_new_amount;
//         output_return_amount = pool.parts[output_pool_part_index].vault.resource_manager().amount_for_withdrawal(output_return_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
//         // // // info!("output return amount: {}", output_return_amount);
//         pool.parts[input_pool_part_index].vault.put(swap_tokens.tokens);
//         output.tokens.push(pool.parts[output_pool_part_index].vault.take(output_return_amount));

//         liquidity_mining_token_amount = get_swap_liquidity_mining_token_amount(pool, pool.parts[input_pool_part_index].vault.resource_address(), input_tokens_amount, pool.parts[output_pool_part_index].vault.resource_address(), output_return_amount);
//     }
//     else {
//         let mut desired_output_amount = input.required_output.exact_amount.unwrap();
//         desired_output_amount = pool.parts[output_pool_part_index].vault.resource_manager().amount_for_withdrawal(desired_output_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
//         // info!("exact output amount provided {}", desired_output_amount);
//         assert!(desired_output_amount < pool.parts[output_pool_part_index].vault.amount(), "The pool does not have enough liquidity to satisfy the required exact amount");
//         let output_token_pool_new_amount = pool.parts[output_pool_part_index].vault.amount() - desired_output_amount;
//         // info!("output token pool new amount {}", output_token_pool_new_amount);
//         let input_token_pool_new_amount = current_product / output_token_pool_new_amount;
//         // info!("input token pool new amount {}", input_token_pool_new_amount);
//         let mut input_token_required_amount = input_token_pool_new_amount - pool.parts[input_pool_part_index].vault.amount();
//         input_token_required_amount = swap_tokens.tokens.resource_manager().amount_for_withdrawal(input_token_required_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
//         // info!("input amount required to satisfy exactly amount {}", input_token_required_amount);
//         let values_after_fees = deduct_fees(&pool, swap_tokens, input, Some(input_token_required_amount));
//         swap_tokens = values_after_fees.0;
//         input = values_after_fees.1;
//         fees_to_collect = values_after_fees.2;
//         // info!("net amount to swap after deducting fees {}", swap_tokens.tokens.amount());
//         // info!("swap_tokens.tokens.amount(): {:?}", swap_tokens.tokens.amount());
//         // info!("input_token_required_amount: {:?}", input_token_required_amount);
//         assert!(swap_tokens.tokens.amount() >= input_token_required_amount, "input amount not sufficient for required exactly amount, you need at least {:?} not including fees", input_token_required_amount);
//         pool.parts[input_pool_part_index].vault.put(swap_tokens.tokens.take(input_token_required_amount));
//         output.tokens.push(pool.parts[output_pool_part_index].vault.take(desired_output_amount));
//         output.tokens.push(swap_tokens.tokens);

//         liquidity_mining_token_amount = get_swap_liquidity_mining_token_amount(pool, pool.parts[input_pool_part_index].vault.resource_address(), input_token_required_amount, pool.parts[output_pool_part_index].vault.resource_address(), desired_output_amount);
//     }

//     while input.input_tokens.len() > 0 {
//         let input_wrapper = input.input_tokens.remove(0);
//         output.tokens.push(input_wrapper.tokens);
//     }
//     // minting liquidity mining rewarding token (1 for trader, multiplier for liquidity providers)
//     // // // info!("minting liquidity mining rewarding token (1 for trader, multiplier for liquidity providers)");
//     // // // info!("minting amount (trader): {}", liquidity_mining_token_amount);
//     // // // info!("minting amount (liquidity providers): {}", liquidity_mining_token_amount * basic_data::LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER);
//     let mut lm_tokens = pool.liquidity_mining_token_resource_manager.mint(liquidity_mining_token_amount * (1 + liquidity_mining_rewards_liquidity_providers_multiplier));
//     output.tokens.push(lm_tokens.take(liquidity_mining_token_amount));
//     // should store same amount * multiplier to liquidity providers
//     //let liquidity_providers_mining_rewards_amount = liquidity_mining_token_amount * shared::LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER;
//     //let liquidity_providers_mining_rewards = pool.liquidity_mining_token_resource_manager.mint(liquidity_providers_mining_rewards_amount);
//     let dummy_fee_rule = FeeRule {
//         rule_type: FeeRuleType::Fixed,
//         resource_address: Some(pool.liquidity_mining_token_resource_manager.address()),
//         value: Decimal::ZERO,
//         collection_strategy: FeeRuleCollectionStrategy::AddToLiquidityMiningRewards
//     };
//     fees_to_collect.push((dummy_fee_rule, lm_tokens));

//     let (treasury_tokens, package_owner_tokens) = collect_fees(pool, fees_to_collect);

//     for _i in 0..output.tokens.len() {
//         //  // // info!("returning {} {:?} to caller", output.tokens[i].amount(), output.tokens[i].resource_address())
//     }

//     return (output, treasury_tokens, package_owner_tokens);
// }



pub fn get_token_spot_price(pool: &FullRangePool, token_resource_address:ResourceAddress, reference_token_resource_address: ResourceAddress) -> Decimal {
    let token_index = get_token_part_index(&pool.parts, token_resource_address, PoolPartType::Liquidity);
    assert!(!(token_index.is_none()), "Unexpected Error: could not find liquidity for token {:?} while trying to find mid-price", token_resource_address);
    let reference_token_index = get_token_part_index(&pool.parts, reference_token_resource_address, PoolPartType::Liquidity);
    assert!(!(reference_token_index.is_none()), "Unexpected Error: could not find liquidity for reference token {:?} while trying to find mid-price", token_resource_address);

    let token_balance = pool.parts[token_index.unwrap()].vault.amount();
    let reference_token_balance = pool.parts[reference_token_index.unwrap()].vault.amount();

    let spot_price = reference_token_balance / token_balance;
    return spot_price;
}

pub fn add_liquidity(pool: &mut FullRangePool, input: AddLiquidityInput) -> AddLiquidityOutput {
    
    
    let output = add_liquidity_with_all_tokens_using_minimum_share(pool, input);
    // let mut output = AddLiquidityOutput {
    //     return_tokens: remaining_tokens,
    //     liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    // };
    // if lp_badge_option.is_some() {
    //     output.liquidity_badge.put(lp_badge_option.unwrap());
    // }
    return output;
}
pub fn remove_liquidity(pool: &mut FullRangePool, input: RemoveLiquidityInput) -> RemoveLiquidityOutput {
    let mut output = RemoveLiquidityOutput {
        return_tokens: vec![],
        liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    };
    let non_fungible: NonFungible<LPBadgeData> = input.liquidity_badge.as_non_fungible().non_fungible();
    let mut badge_data = non_fungible.data();

    
    let lp_amount_to_remove = input.remove_tokens[0].remove_percentage * badge_data.lp_data[0].lp_amount;
    let percentage_of_pool = lp_amount_to_remove / pool.lp_data.total_lp_amount;
    for i in 0..pool.parts.len() {
        if pool.parts[i].part_type == PoolPartType::Liquidity && pool.parts[i].vault.amount() > Decimal::ZERO {
            let mut amount_to_take = pool.parts[i].vault.amount() * percentage_of_pool;
            amount_to_take = pool.parts[i].vault.resource_manager().amount_for_withdrawal(amount_to_take, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
            if amount_to_take > Decimal::ZERO {
                let bucket = pool.parts[i].vault.take(amount_to_take);
                output.return_tokens.push(bucket);
            }
        }
    }
    if input.remove_tokens[0].remove_percentage == Decimal::ONE {
        // removing all liquidity
        // return all owned fees and burn the lp badge
        let withdraw_fees_input = WithdrawFeesInput
        {
            liquidity_badge_proof: input.liquidity_badge.create_proof_of_all()
        };
        let mut withdraw_fees_output = withdraw_collected_fees(pool, withdraw_fees_input);
        while withdraw_fees_output.return_tokens.len() > 0 {
            let bucket = withdraw_fees_output.return_tokens.remove(0);
            output.return_tokens.push(bucket);
        }

        let withdraw_liquidity_mining_rewards_input = WithdrawLiquidityMiningRewardsInput
        {
            liquidity_badge_proof: input.liquidity_badge.create_proof_of_all()
        };
        let mut withdraw_liquidity_mining_rewards_output = withdraw_liquidity_mining_rewards(pool, withdraw_liquidity_mining_rewards_input);
        while withdraw_liquidity_mining_rewards_output.return_tokens.len() > 0 {
            let bucket = withdraw_liquidity_mining_rewards_output.return_tokens.remove(0);
            output.return_tokens.push(bucket);
        }
        
        let withdraw_removed_tokens_liquidity_input = WithdrawRemovedTokensLiquidityInput
        {
            liquidity_badge_proof: input.liquidity_badge.create_proof_of_all()
        };
        let mut withdraw_removed_tokens_liquidity_output = withdraw_removed_tokens_liquidity(pool, withdraw_removed_tokens_liquidity_input);
        while withdraw_removed_tokens_liquidity_output.return_tokens.len() > 0 {
            let bucket = withdraw_removed_tokens_liquidity_output.return_tokens.remove(0);
            output.return_tokens.push(bucket);
        }
        
        for x in 0..pool.lp_data.liquidity_providers.len() {
            if &pool.lp_data.liquidity_providers[x] == non_fungible.local_id() {
                pool.lp_data.liquidity_providers.remove(x);
                break;
            }
        }
        input.liquidity_badge.burn();
    }
    else {
        badge_data.lp_data[0].lp_amount -= lp_amount_to_remove;
        pool.lp_badge_resource_manager.update_non_fungible_data(&non_fungible.local_id(), "lp_data", badge_data.lp_data);
        output.return_tokens.push(input.liquidity_badge);
    }
    pool.lp_data.total_lp_amount -= lp_amount_to_remove;
    return output;
}
pub fn withdraw_collected_fees(pool: &mut FullRangePool, input: WithdrawFeesInput) -> WithdrawFeesOutput {
    assign_unassigned_amounts(pool);
    let mut output = WithdrawFeesOutput{
        return_tokens: vec![]
    };
    let checked_proof: CheckedProof = input.liquidity_badge_proof.check(pool.lp_badge_resource_manager.address());
    let non_fungible: NonFungible<LPBadgeData> = checked_proof.as_non_fungible().non_fungible();
    let mut remove_item = false;
    {
        let due_amounts = pool.lp_data.liquidity_providers_due_amounts.get_mut(non_fungible.local_id());
        if due_amounts.is_some() {
            let mut due_amounts_unwrapped = due_amounts.unwrap();
            let mut i: usize = 0;
            while i < due_amounts_unwrapped.len() {
                if due_amounts_unwrapped[i].due_amount_type == LPDueAmountType::Fees {
                    let due_amount = due_amounts_unwrapped.swap_remove(i);
                    let pool_part_index = get_token_part_index(&pool.parts, due_amount.resource_address, PoolPartType::LiquidityProvidersFee).unwrap();
                    // make sure the collected fee has enough amount because there might be rounding errors
                    let mut amount_to_take: Decimal;
                    if due_amount.amount <= pool.parts[pool_part_index].vault.amount() {
                        amount_to_take = due_amount.amount;
                        amount_to_take = pool.parts[pool_part_index].vault.resource_manager().amount_for_withdrawal(amount_to_take, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
                    }
                    else {
                        amount_to_take = pool.parts[pool_part_index].vault.amount();
                    }
                    let bucket = pool.parts[pool_part_index].vault.take(amount_to_take);
                    output.return_tokens.push(bucket);
                    pool.parts[pool_part_index].assigned_amount = Some(pool.parts[pool_part_index].assigned_amount.unwrap() - amount_to_take);
                    if pool.parts[pool_part_index].assigned_amount.unwrap() < Decimal::ZERO {
                        pool.parts[pool_part_index].assigned_amount = Some(Decimal::ZERO);
                    }

                    // Can't remove vaults
                    // if pool.parts[pool_part_index].vault.amount() == Decimal::ZERO {
                    //     pool.parts.swap_remove(pool_part_index);
                    // }
                }
                else {
                    i = i + 1;
                }
            }
            if due_amounts_unwrapped.len() == 0 {
                remove_item = true;
            }
        }
    }
    if remove_item {
        pool.lp_data.liquidity_providers_due_amounts.remove(non_fungible.local_id());
    }
    checked_proof.drop();
    return output;
}
pub fn withdraw_removed_tokens_liquidity(pool: &mut FullRangePool, input: WithdrawRemovedTokensLiquidityInput) -> WithdrawRemovedTokensLiquidityOutput {
    assign_unassigned_amounts(pool);
    let mut output = WithdrawRemovedTokensLiquidityOutput{
        return_tokens: vec![]
    };
    let checked_proof: CheckedProof = input.liquidity_badge_proof.check(pool.lp_badge_resource_manager.address());
    let non_fungible: NonFungible<LPBadgeData> = checked_proof.as_non_fungible().non_fungible();
    let mut remove_item = false;
    {
        let due_amounts = pool.lp_data.liquidity_providers_due_amounts.get_mut(non_fungible.local_id());
        if due_amounts.is_some() {
            let mut due_amounts_unwrapped = due_amounts.unwrap();
            let mut i: usize = 0;
            while i < due_amounts_unwrapped.len() {
                if due_amounts_unwrapped[i].due_amount_type == LPDueAmountType::Liquidity {
                    let due_amount = due_amounts_unwrapped.swap_remove(i);
                    let pool_part_index = get_token_part_index(&pool.parts, due_amount.resource_address, PoolPartType::LiquidityProvidersDueLiquidity).unwrap();
                    // make sure the collected fee has enough amount because there might be rounding errors
                    let mut amount_to_take: Decimal;
                    if due_amount.amount <= pool.parts[pool_part_index].vault.amount() {
                        amount_to_take = due_amount.amount;
                        amount_to_take = pool.parts[pool_part_index].vault.resource_manager().amount_for_withdrawal(amount_to_take, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
                    }
                    else {
                        amount_to_take = pool.parts[pool_part_index].vault.amount();
                    }
                    let bucket = pool.parts[pool_part_index].vault.take(amount_to_take);
                    output.return_tokens.push(bucket);
                    pool.parts[pool_part_index].assigned_amount = Some(pool.parts[pool_part_index].assigned_amount.unwrap() - amount_to_take);
                    if pool.parts[pool_part_index].assigned_amount.unwrap() < Decimal::ZERO {
                        pool.parts[pool_part_index].assigned_amount = Some(Decimal::ZERO);
                    }

                    // Can't remove vaults
                    // if pool.parts[pool_part_index].vault.amount() == Decimal::ZERO {
                    //     pool.parts.swap_remove(pool_part_index);
                    // }
                }
                else {
                    i = i + 1;
                }
            }
            if due_amounts_unwrapped.len() == 0 {
                remove_item = true;
            }
        }
    }
    if remove_item {
        pool.lp_data.liquidity_providers_due_amounts.remove(non_fungible.local_id());
    }
    checked_proof.drop();
    return output;
}
pub fn withdraw_liquidity_mining_rewards(pool: &mut FullRangePool, input: WithdrawLiquidityMiningRewardsInput) -> WithdrawLiquidityMiningRewardsOutput {
    assign_unassigned_amounts(pool);
    let mut output = WithdrawLiquidityMiningRewardsOutput{
        return_tokens: vec![]
    };
    let checked_proof: CheckedProof = input.liquidity_badge_proof.check(pool.lp_badge_resource_manager.address());
    let non_fungible: NonFungible<LPBadgeData> = checked_proof.as_non_fungible().non_fungible();
    let mut remove_item = false;
    {
        let due_amounts = pool.lp_data.liquidity_providers_due_amounts.get_mut(non_fungible.local_id());
        if due_amounts.is_some() {
            let mut due_amounts_unwrapped = due_amounts.unwrap();
            let mut i: usize = 0;
            while i < due_amounts_unwrapped.len() {
                if due_amounts_unwrapped[i].due_amount_type == LPDueAmountType::LiquidityMiningRewards {
                    let due_amount = due_amounts_unwrapped.swap_remove(i);
                    let pool_part_index = get_token_part_index(&pool.parts, due_amount.resource_address, PoolPartType::LiquidityMiningRewards).unwrap();
                    // make sure the collected fee has enough amount because there might be rounding errors
                    let mut amount_to_take: Decimal;
                    if due_amount.amount <= pool.parts[pool_part_index].vault.amount() {
                        amount_to_take = due_amount.amount;
                        amount_to_take = pool.parts[pool_part_index].vault.resource_manager().amount_for_withdrawal(amount_to_take, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
                    }
                    else {
                        amount_to_take = pool.parts[pool_part_index].vault.amount();
                    }
                    let bucket = pool.parts[pool_part_index].vault.take(amount_to_take);
                    output.return_tokens.push(bucket);
                    pool.parts[pool_part_index].assigned_amount = Some(pool.parts[pool_part_index].assigned_amount.unwrap() - amount_to_take);
                    if pool.parts[pool_part_index].assigned_amount.unwrap() < Decimal::ZERO {
                        pool.parts[pool_part_index].assigned_amount = Some(Decimal::ZERO);
                    }

                    // Can't remove vaults
                    // if pool.parts[pool_part_index].vault.amount() == Decimal::ZERO {
                    //     pool.parts.swap_remove(pool_part_index);
                    // }
                }
                else {
                    i = i + 1;
                }
            }
            if due_amounts_unwrapped.len() == 0 {
                remove_item = true;
            }
        }
    }
    if remove_item {
        pool.lp_data.liquidity_providers_due_amounts.remove(non_fungible.local_id());
    }
    checked_proof.drop();
    return output;
}
pub fn withdraw_manager_collected_fees(pool: &mut FullRangePool, _input: WithdrawManagerFeesInput) -> WithdrawManagerFeesOutput {
    let mut output = WithdrawManagerFeesOutput{
        return_tokens: vec![]
    };
    for i in 0..pool.parts.len() {
        if pool.parts[i].part_type == PoolPartType::PoolManagerFee {
            let bucket = pool.parts[i].vault.take_all();
            output.return_tokens.push(bucket);
        }
    }
    return output;
}
pub fn get_liquidity_tokens_count(pool: &FullRangePool) -> i32 {
    let mut count = 0;
    for i in 0..pool.parts.len() {
        // if amount = zero it means the liquidity token is removed before
        if pool.parts[i].part_type == PoolPartType::Liquidity && pool.parts[i].vault.amount() > Decimal::ZERO {
            count = count + 1;
        }
    }
    return count;
}
pub fn add_liquidity_token(pool: &mut FullRangePool, mut input: AddLiquidityTokenInput, current_liquidity_tokens_count: i32, token_part_index: Option<usize>) -> AddLiquidityTokenOutput {
    assign_unassigned_amounts(pool);
    let lp_data;
    if current_liquidity_tokens_count == 0 {
        let mut actual_liquidity_amounts: Vec<(ResourceAddress, Decimal, Option<Decimal>)> = vec![];
        actual_liquidity_amounts.push((input.liquidity_token.tokens.resource_address(), input.liquidity_token.tokens.amount(), None));
        lp_data = calculate_lp_amount_from_liquidity(pool.pool_type, actual_liquidity_amounts);
    }
    else {
        let lp_amount_percentage = Decimal::ONE / current_liquidity_tokens_count;
        let lp_amount = pool.lp_data.total_lp_amount * lp_amount_percentage;
        lp_data = vec![
            LPBadgeLPUnitData {
                resource_address: None,
                lp_amount: lp_amount
            }
        ];
    }
    add_liquidity_token_common_logic(pool, &mut input, token_part_index);
    
    let lp_badge_option = add_liquidity_handle_lp_badge(pool, lp_data, input.existing_liquidity_badge, None);
    let mut output = AddLiquidityTokenOutput {
        return_tokens: vec![],
        liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    };
    if lp_badge_option.is_some() {
        output.liquidity_badge.put(lp_badge_option.unwrap());
    }
    input.liquidity_token.tokens.drop_empty();
    return output;
}
pub fn remove_liquidity_token(pool: &mut FullRangePool, input: RemoveLiquidityTokenInput) -> RemoveLiquidityTokenOutput {
    let token_part_index = get_token_part_index(&pool.parts, input.token_address, PoolPartType::Liquidity);
    if token_part_index.is_none() {
        panic!("token does not exist in the pool");
    }
    // can't remove Vaults!
    //let mut removed_part = pool.parts.swap_remove(token_part_index.unwrap());
    // sorry for the long name :D
    let mut liquidity_to_collect_as_fees_for_lps_to_withdraw: Vec<(FeeRule, Bucket)> = vec![];
    let dummy_fee_rule = FeeRule {
        rule_type: FeeRuleType::Fixed,
        resource_address: Some(input.token_address),
        value: Decimal::ZERO,
        collection_strategy: FeeRuleCollectionStrategy::AddToRemoveTokensLiquidity
    };
    liquidity_to_collect_as_fees_for_lps_to_withdraw.push((dummy_fee_rule, pool.parts[token_part_index.unwrap()].vault.take_all()));
    crate::full_range_pool::shared_logic::collect_fees(pool, liquidity_to_collect_as_fees_for_lps_to_withdraw);
    let current_tokens_count = crate::full_range_pool::full_range_pool_logic::get_liquidity_tokens_count(pool);
    if current_tokens_count == 0 {
        assign_unassigned_amounts(pool);
        let resource_manager = pool.lp_badge_resource_manager;
        for x in 0..pool.lp_data.liquidity_providers.len() {
            let mut badge_data = resource_manager.get_non_fungible_data::<LPBadgeData>(&pool.lp_data.liquidity_providers[x]);
            for i in 0..badge_data.lp_data.len() {
                badge_data.lp_data[i].lp_amount = Decimal::ZERO;
            }
            pool.lp_badge_resource_manager.update_non_fungible_data(&pool.lp_data.liquidity_providers[x], "lp_data", badge_data.lp_data);
        }
        pool.lp_data.total_lp_amount = Decimal::ZERO;
    }
    let output = RemoveLiquidityTokenOutput {
        
    };
    return output;
}
