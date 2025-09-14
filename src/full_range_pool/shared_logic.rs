use scrypto::prelude::*;
use crate::dex_organizer::custom_types::*;
use crate::shared::custom_types::*;
use crate::full_range_pool::custom_types::*;
#[path = "../basic_data.rs"] mod basic_data;
use crate::full_range_pool::full_range_pool::full_range_pool::FullRangePool;

pub fn pool_creation_validations(input: &PoolInitializationInput, settings: Settings) {
    assert!(input.initial_liquidity.len() > 1, "pool must be created with 2 or more tokens!");
    
    let max_tokens = settings.get_setting(basic_data::SETTINGS_MAX_TOKENS_KEY.to_string()).unwrap().value.parse::<usize>().unwrap();
    // info!("max tokens: {:?}", max_tokens);
    assert!(input.initial_liquidity.len() <= max_tokens, "pool must be created with at max {:?} tokens!", max_tokens);
    
    // validate liquidity tokens
    for i in 0..(input.initial_liquidity.len()-1) {
        for x in (i+1)..input.initial_liquidity.len() {
            assert!(input.initial_liquidity[i].tokens.resource_address() != input.initial_liquidity[x].tokens.resource_address(), "liquidity tokens must be unique");
        }
        assert!(matches!(ResourceManager::from_address(input.initial_liquidity[i].tokens.resource_address()).resource_type(), ResourceType::Fungible { .. }), "liqiudity tokens must be fungible tokens");
    }

    let max_rules = settings.get_setting(basic_data::SETTINGS_MAX_RULES_KEY.to_string()).unwrap().value.parse::<usize>().unwrap();
    assert!(input.rules.len() <= max_rules, "pool must be created with at max {:?} rules!", max_rules);
    
    // validate fee rules
    let mut total_percentages = Decimal::ZERO;
    for i in 0..input.rules.len() {
        // make sure total of percentage fee rules does not exceed 1
        match &input.rules[i] {
            PoolRule::FeeRule(fee_rule) => {
                if fee_rule.rule_type == FeeRuleType::Percentage {
                    total_percentages = total_percentages + fee_rule.value;
                }
            },
            PoolRule::Custom(_string_value) => {
            }
        }
        validate_rule(&input.rules[i], input.liquidity_type, Some(&input.initial_liquidity), None);
    }
    assert!(total_percentages <= Decimal::ONE, "Total percentages of fee rules cannot exceed 100%");
    
    if input.pool_type == PoolType::FullRange {
        for i in 0..input.initial_liquidity.len() {
            assert!(input.initial_liquidity[i].weight.is_none(), "can not have value for token allocation percentage for normal full range pools!");
        }
    }
    else if input.pool_type == PoolType::Index {
        let mut total_liquidity_weights = Decimal::ZERO;
        for i in 0..input.initial_liquidity.len() {
            assert!(input.initial_liquidity[i].weight.is_some(), "must have value for liquidity weight for full range index pools!");
            total_liquidity_weights = total_liquidity_weights + input.initial_liquidity[i].weight.unwrap();
        }
        assert!(total_liquidity_weights == Decimal::ONE, "Total liquidity weights must equal to 100%");
        assert!(input.index_pool_options.is_some(), "must have value for index pool options for full range index pools!");
    }
}
pub fn validate_rule(rule: &PoolRule, liquidity_type: PoolLiquidityType, initial_liquidity: Option<&Vec<NewLiquidityItem>>, pool_parts: Option<&Vec<PoolPart>>) {
    match rule {
        PoolRule::FeeRule(fee_rule) => {
            validate_fee_rule(fee_rule.into(), liquidity_type, initial_liquidity, pool_parts);
        },
        // PoolRule::FixedPointRule(_fixed_point_rule) => {
        //     panic!("full range pool does not support fixed point rules");
        // },
        PoolRule::Custom(_string_value) => {
            // // // info!("for testing {}", string_value);
            panic!("custom string rules are not yet supported");
        }
    }
}
pub fn validate_fee_rule(fee_rule: &FeeRule, liquidity_type: PoolLiquidityType, initial_liquidity: Option<&Vec<NewLiquidityItem>>, pool_parts: Option<&Vec<PoolPart>>) {
    if fee_rule.rule_type == FeeRuleType::Percentage {
        if fee_rule.resource_address.is_none()
        {
            // means percentage of swapped token, valid
        }
        else
        {
            // means percentage based on mid-price, the pool must have liquidity of that token
            let found_liquidity_token = validate_fee_rule_find_token(fee_rule.resource_address.unwrap(), initial_liquidity, pool_parts);
            assert!(found_liquidity_token, "can't have a fee rule of type {:?} with a resource address defined must be for a token that the pool does not have liquidity for!", fee_rule.rule_type);
        }
    }
    else if fee_rule.rule_type == FeeRuleType::Fixed {
        assert!(!(fee_rule.resource_address.is_none()), "fee rules of type {:?} must have a resource address defined!", fee_rule.rule_type);
        assert!(matches!(ResourceManager::from_address(fee_rule.resource_address.unwrap()).resource_type(), ResourceType::Fungible { .. }), "fee tokens must be fungible tokens");
        if fee_rule.collection_strategy == FeeRuleCollectionStrategy::AddToLiquidity {
            // find liquidity token
            let found_liquidity_token = validate_fee_rule_find_token(fee_rule.resource_address.unwrap(), initial_liquidity, pool_parts);
            assert!(found_liquidity_token, "can't have a fixed fee rule with add to liquidity collection strategy for a token that the pool does not have liquidity for!");
        }
    }
    if liquidity_type != PoolLiquidityType::Private && fee_rule.collection_strategy == FeeRuleCollectionStrategy::AddToPoolManagerFees {
        panic!("can't have a fixed fee rule with add to pool manager fees collection strategy for a public pool that has no manager!");
    }
}
fn validate_fee_rule_find_token(token_resource_address: ResourceAddress, initial_liquidity: Option<&Vec<NewLiquidityItem>>, pool_parts: Option<&Vec<PoolPart>>) -> bool {
    if !(initial_liquidity.is_none()) {
        let initial_liquidity_unwrapped = initial_liquidity.unwrap();
        for x in 0..initial_liquidity_unwrapped.len() {
            if initial_liquidity_unwrapped[x].tokens.resource_address() == token_resource_address {
                return true;
            }
        }
    }
    else if !(pool_parts.is_none()) {
        let pool_parts_unwrapped = pool_parts.unwrap();
        let part_index = get_token_part_index(pool_parts_unwrapped, token_resource_address, PoolPartType::Liquidity);
        return !(part_index.is_none());
    }
    return false;
}
pub fn get_token_part_index(pool_parts: &Vec<PoolPart>, resource_address: ResourceAddress, part_type: PoolPartType) -> Option<usize> {
    for i in 0..pool_parts.len() {
        if pool_parts[i].vault.resource_address() == resource_address && pool_parts[i].part_type == part_type {
            return Some(i);
        }
    }
    return None;
}
pub fn get_lp_resource_index(lp_badge_data_units: &Vec<LPBadgeLPUnitData>, resource_address: ResourceAddress) -> Option<usize> {
    for i in 0..lp_badge_data_units.len() {
        if lp_badge_data_units[i].resource_address.unwrap() == resource_address {
            return Some(i);
        }
    }
    return None;
}
pub fn validate_add_liquidity_token_input(pool: &mut FullRangePool, input: &AddLiquidityTokenInput, settings: Settings) ->
    (
        i32,                  // current_liquidity_tokens_count
        Option<usize>       // token_part_index
    ) {
    let max_tokens = settings.get_setting(basic_data::SETTINGS_MAX_TOKENS_KEY.to_string()).unwrap().value.parse::<i32>().unwrap();
    let current_tokens_count = crate::full_range_pool::full_range_pool_logic::get_liquidity_tokens_count(pool);
    assert!(current_tokens_count + 1 <= max_tokens, "pool can have at max {:?} liquidity tokens!", max_tokens);
    if pool.pool_type == PoolType::FullRange {
        assert!(input.liquidity_token.weight.is_none(), "can not have value for liquidity token weight for full range normal pools!");
        assert!(input.change_weight_token_resource_address.is_none(), "can not have value for change weight token resource address for full range index pools!");
    }
    else if pool.pool_type == PoolType::Index {
        assert!(input.liquidity_token.weight.is_some(), "must have value for liquidity token weight for full range index pools!");
        if input.change_weight_token_resource_address.is_some() {
            let token_part_index = get_token_part_index(&pool.parts, input.change_weight_token_resource_address.unwrap(), PoolPartType::Liquidity);
            assert!(token_part_index.is_some(), "provided token address for change weight token resource address does not exist as liquidity in the pool!");
        }
    }
    let token_part_index = get_token_part_index(&pool.parts, input.liquidity_token.tokens.resource_address(), PoolPartType::Liquidity);
    if token_part_index.is_some() {
        // if amount is zero, it means the token is removed previously from liquidity
        assert!(pool.parts[token_part_index.unwrap()].vault.amount() == Decimal::ZERO, "token already exists in the pool!");
        // assert!(pool.parts[token_part_index.unwrap()].liquidity_enabled == Some(false), "token already exists in the pool but disabled!, use enable_liquidity_token() instead!");        // add normally if disabled, then enable it , or enable then add, doesn't matter
    }
    return (current_tokens_count, token_part_index);
}
pub fn assign_unassigned_amounts(pool: &mut FullRangePool) {
    let resource_manager = pool.lp_badge_resource_manager;
    // // info!("pool parts length: {:?}", pool.parts.len());
    for i in 0..pool.parts.len() {
        // // info!("pool parts loop");
        if pool.parts[i].part_type == PoolPartType::LiquidityProvidersFee || pool.parts[i].part_type == PoolPartType::LiquidityProvidersDueLiquidity || pool.parts[i].part_type == PoolPartType::LiquidityMiningRewards {
            // // info!("pool parts[{:?}].part_type: {:?}", i, pool.parts[i].part_type);
            let unassigned_amount = pool.parts[i].vault.amount() - pool.parts[i].assigned_amount.unwrap();
            // // info!("pool parts[{:?}].vault::amount: {:?}", i, pool.parts[i].vault.amount());
            // // info!("pool parts[{:?}].assigned_amount: {:?}", i, pool.parts[i].assigned_amount);
            // // info!("pool parts[{:?}]::unassigned_amount: {:?}", i, unassigned_amount);
            if unassigned_amount > Decimal::ZERO
            {
                // // info!("pool.lp_data.liquidity_providers.len(): {:?}", pool.lp_data.liquidity_providers.len());
                let mut total_new_assigned_amount = Decimal::ZERO;
                for x in 0..pool.lp_data.liquidity_providers.len() {
                    let badge_data = resource_manager.get_non_fungible_data::<LPBadgeData>(&pool.lp_data.liquidity_providers[x]);
                    let badge_lp_amount = get_lp_data_total_lp_amount(badge_data.lp_data);
                    let lp_share = badge_lp_amount / pool.lp_data.total_lp_amount;
                    let amount = unassigned_amount * lp_share;
                    // // info!("pool.lp_data.liquidity_providers[{:?}]: {:?}", x, pool.lp_data.liquidity_providers[x]);
                    if amount > Decimal::ZERO {
                        let mut found_item = false;
                        {
                            let due_amounts = pool.lp_data.liquidity_providers_due_amounts.get_mut(&pool.lp_data.liquidity_providers[x]);
                            if due_amounts.is_some() {
                                // // info!("found due_amounts");
                                found_item = true;
                            }
                        }
                        if !found_item {
                            // // info!("due_amounts not found, creating new");
                            let new_due_amounts: Vec<LPDueAmount> = vec![];
                            pool.lp_data.liquidity_providers_due_amounts.insert(pool.lp_data.liquidity_providers[x].clone(), new_due_amounts);
                        }
                        let due_amounts = pool.lp_data.liquidity_providers_due_amounts.get_mut(&pool.lp_data.liquidity_providers[x]);
                        let mut due_amounts_unwrapped = due_amounts.unwrap();

                        let mut due_amount_type: LPDueAmountType = LPDueAmountType::Fees;   // just the starting point because of the compiler "uninitialized" error
                        if pool.parts[i].part_type == PoolPartType::LiquidityProvidersFee {
                            due_amount_type = LPDueAmountType::Fees
                        }
                        else if pool.parts[i].part_type == PoolPartType::LiquidityProvidersDueLiquidity {
                            due_amount_type = LPDueAmountType::Liquidity
                        }
                        else if pool.parts[i].part_type == PoolPartType::LiquidityMiningRewards {
                            due_amount_type = LPDueAmountType::LiquidityMiningRewards
                        }
                        let mut due_fee_index: Option<usize> = None;
                        for x in 0..due_amounts_unwrapped.len() {
                            if due_amounts_unwrapped[x].due_amount_type == due_amount_type && due_amounts_unwrapped[x].resource_address == pool.parts[i].vault.resource_address() {
                                due_fee_index = Some(x);
                                // // info!("found due_fee_index: {:?}", due_fee_index);
                            }
                        }
                        if due_fee_index.is_none() {
                            // // info!("did not find due_fee_index, creating new LPDueAmount");
                            let new_due_amount = LPDueAmount {
                                due_amount_type: due_amount_type,
                                resource_address: pool.parts[i].vault.resource_address(),
                                amount: amount
                            };
                            due_amounts_unwrapped.push(new_due_amount);
                        }
                        else {
                            // // info!("accessing the found due_fee_index: {:?}, due_fee_index", due_fee_index);
                            // // info!("current due amount: {:?}", due_amounts_unwrapped[due_fee_index.unwrap()].amount);
                            due_amounts_unwrapped[due_fee_index.unwrap()].amount += amount;
                            // // info!("new due amount: {:?}", due_amounts_unwrapped[due_fee_index.unwrap()].amount);
                        };
                        //resource_manager.update_non_fungible_data(&&pool.lp_data.liquidity_providers[x], "due_amounts", &badge_data.due_amounts);
                        total_new_assigned_amount += amount;
                    }
                }
                pool.parts[i].assigned_amount = Some(pool.parts[i].assigned_amount.unwrap() + total_new_assigned_amount);
            }
        }
    }
}
pub fn get_lp_data_total_lp_amount(lp_data: Vec<LPBadgeLPUnitData>) -> Decimal {
    let mut total_lp_amount = Decimal::ZERO;
    for i in 0..lp_data.len() {
        total_lp_amount = total_lp_amount + lp_data[i].lp_amount;
    }
    return total_lp_amount;
}
pub fn calculate_lp_amount_from_liquidity(pool_type: PoolType, liquidity_amounts: Vec<(ResourceAddress, Decimal, Option<Decimal>)>) -> Vec<LPBadgeLPUnitData> {
    // liquidity_amounts: (Resource, Amount, Weight)
    
    // let mut total_lp_amount = PreciseDecimal::ONE;
    // for i in 0..liquidity_amounts.len() {
    //     total_lp_amount = total_lp_amount * liquidity_amounts[i].1;
    //     // if pool_type == PoolType::Index {            // Don't
    //     //     total_lp_amount = total_lp_amount * liquidity_amounts[i].2.unwrap()
    //     // }
    // }
    // for _i in 0..liquidity_amounts.len() - 1 {
    //     total_lp_amount = total_lp_amount.checked_sqrt().unwrap();
    // }

    let root_order = liquidity_amounts.len();
    // let mut total_lp_amount = liquidity_amounts
    //                                             .into_iter()
    //                                             .try_fold(PreciseDecimal::ONE, |accumulator, value| {
    //                                                 value.1
    //                                                     .checked_nth_root(root_order as u32)
    //                                                     .and_then(|value| value.checked_mul(accumulator))
    //                                             })
    //                                             .and_then(|value| value.checked_round(18, RoundingMode::ToPositiveInfinity));

    let mut total_lp_amount = PreciseDecimal::ONE;
    for i in 0..liquidity_amounts.len() {
        let root = liquidity_amounts[i].1.checked_nth_root(root_order as u32).unwrap();
        total_lp_amount = total_lp_amount * root;
        // if pool_type == PoolType::Index {            // Don't
        //     total_lp_amount = total_lp_amount * liquidity_amounts[i].2.unwrap()
        // }
    }

    let total_lp_amount_decimal = Decimal::try_from(total_lp_amount.checked_round(18, RoundingMode::ToPositiveInfinity).unwrap()).unwrap();
    let lp_badge_units_data = construct_lp_badge_units_data(pool_type, liquidity_amounts, total_lp_amount_decimal);
    return lp_badge_units_data;
}
pub fn construct_lp_badge_units_data(pool_type: PoolType, liquidity_amounts: Vec<(ResourceAddress, Decimal, Option<Decimal>)>, total_lp_amount_decimal: Decimal) -> Vec<LPBadgeLPUnitData> {
    let mut lp_badge_units_data: Vec<LPBadgeLPUnitData> = vec![];
    if pool_type == PoolType::FullRange {
        let unit_data = LPBadgeLPUnitData {
            resource_address: None,
            lp_amount: total_lp_amount_decimal
        };
        lp_badge_units_data.push(unit_data);
    }
    else if pool_type == PoolType::Index {
        let mut remaining_lp_amount = total_lp_amount_decimal;
        for i in 0..liquidity_amounts.len() {
            let unit_lp_amount = total_lp_amount_decimal * liquidity_amounts[i].2.unwrap();
            let mut unit_data = LPBadgeLPUnitData {
                resource_address: Some(liquidity_amounts[i].0),
                lp_amount: unit_lp_amount
            };
            if (i == (liquidity_amounts.len() - 1)) && unit_data.lp_amount != remaining_lp_amount {
                unit_data.lp_amount = remaining_lp_amount;
            }
            remaining_lp_amount = remaining_lp_amount - unit_data.lp_amount;
            lp_badge_units_data.push(unit_data);
        }
    }
    return lp_badge_units_data;
}
pub fn validate_add_liquidity_input(pool: &mut FullRangePool, input: &AddLiquidityInput) {
    let mut must_provide_all_tokens: bool = false;
    if pool.pool_type == PoolType::FullRange {
        must_provide_all_tokens = true;
    }
    else if pool.pool_type == PoolType::Index {
        if pool.index_pool_options.unwrap().enable_weights_changing {
            must_provide_all_tokens = false;
        }
        else {
            must_provide_all_tokens = true;
        }
    }
    for x in 0..input.liquidity_tokens.len() {
        assert!(input.liquidity_tokens[x].weight.is_none(), "Cannot provide weights for added liquidity");
    }
    
    if must_provide_all_tokens {
        // make sure all liquidity tokens are provided
        for x in 0..pool.parts.len() {
            // if part amount is zero it means the liquidity token was removed before
            if pool.parts[x].part_type == PoolPartType::Liquidity && pool.parts[x].vault.amount() > Decimal::ZERO {
                let mut found_tokens = false;
                for y in 0..input.liquidity_tokens.len() {
                    if pool.parts[x].vault.resource_address() == input.liquidity_tokens[y].tokens.resource_address() {
                        found_tokens = true;
                        break;
                    }
                }
                assert!(found_tokens, "Tokens {:?} not provided!", pool.parts[x].vault.resource_address())
            }
        }
    }
    else {
        // make sure any of the passed tokens exist in the pool
        let mut found_part = false;
        for x in 0..input.liquidity_tokens.len() {
            let token_part_index = get_token_part_index(&pool.parts, input.liquidity_tokens[x].tokens.resource_address(), PoolPartType::Liquidity);
            if token_part_index.is_some() {
                found_part = true;
                break;
            }
        }
        assert!(found_part, "No liquidity tokens are provided!");
    }
}

pub fn add_liquidity_with_all_tokens_using_minimum_share(pool: &mut FullRangePool, mut input: AddLiquidityInput) -> AddLiquidityOutput {
    // determine minimum share
    // info!("Calculating mimimum share!");
    // info!("Setting mimimum share starting point of {}", Decimal::MAX);
    let mut minimum_share: Decimal = Decimal::MAX;
    for x in 0..input.liquidity_tokens.len() {
        let part_index_option = get_token_part_index(&pool.parts, input.liquidity_tokens[x].tokens.resource_address(), PoolPartType::Liquidity);
        if part_index_option.is_some() {
            let part_index = part_index_option.unwrap();
            // if amount is zero, it means the liquidity token was removed before
            if pool.parts[part_index].vault.amount() > Decimal::ZERO {
                let share = input.liquidity_tokens[x].tokens.amount() / pool.parts[part_index].vault.amount();
                if share < minimum_share {
                    // info!("{} is less than {}, changing minimum share", share, minimum_share);
                    minimum_share = share;
                }
                else {
                    // info!("{} is NOT less than {}, keeping minimum share", share, minimum_share);
                }
            }
        }
    }
    // info!("Mimimum share: {}", minimum_share);

    let mut take_liquidity_as_is = false;
    if minimum_share <= Decimal::ZERO {
        panic!("Minimum share can't be zero or begative number");
    }
    else if minimum_share == Decimal::MAX {
        // the pool has all tokens with 0 liquidity (all LPs withdrawn their liquidity), should accept all provided liquidity as is
        take_liquidity_as_is = true;
    }

    // info!("Added lp amount: {}", lp_amount);

    let mut actual_liquidity_amounts: Vec<(ResourceAddress, Decimal, Option<Decimal>)> = vec![];
    let mut remaining_tokens: Vec<Bucket>= vec![];
    // add liquidity
    while input.liquidity_tokens.len() > 0 {
        let mut liquidity_item = input.liquidity_tokens.remove(0);
        let part_index_option = get_token_part_index(&pool.parts, liquidity_item.tokens.resource_address(), PoolPartType::Liquidity);
        if part_index_option.is_some() {
            let part_index = part_index_option.unwrap();
            let mut liquidity_amount: Decimal;
            if take_liquidity_as_is {
                liquidity_amount = liquidity_item.tokens.amount();
            }
            else {
                liquidity_amount = pool.parts[part_index].vault.amount() * minimum_share;
                liquidity_amount = pool.parts[part_index].vault.resource_manager().amount_for_withdrawal(liquidity_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
            }
            actual_liquidity_amounts.push((liquidity_item.tokens.resource_address(), liquidity_amount, pool.parts[part_index].liquidity_weight));
             
            // info!("Adding liquidity of {} {:?}", liquidity_amount, tokens.resource_address());
            pool.parts[part_index].vault.put(liquidity_item.tokens.take(liquidity_amount));
        }
        remaining_tokens.push(liquidity_item.tokens)
    }

    let lp_data: Vec<LPBadgeLPUnitData>;
    if take_liquidity_as_is {
        // actual_liquidity_amounts = input.liquidity_tokens.iter().map(|item|(item.tokens.resource_address(), item.tokens.amount(), item.weight)).collect();
        lp_data = calculate_lp_amount_from_liquidity(pool.pool_type, actual_liquidity_amounts);
    }
    else {
        // lp_data = vec![
        //         LPBadgeLPUnitData {
        //             resource_address: None,
        //             lp_amount: minimum_share * pool.lp_data.total_lp_amount
        //         }
        //     ];
        lp_data = construct_lp_badge_units_data(pool.pool_type, actual_liquidity_amounts, minimum_share * pool.lp_data.total_lp_amount);
    }

    // mint new liquidity badge or modify provided one
    let lp_badge_option = add_liquidity_handle_lp_badge(pool, lp_data, input.existing_liquidity_badge, None);
    
    let mut output = AddLiquidityOutput {
        return_tokens: remaining_tokens,
        liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    };
    if lp_badge_option.is_some() {
        output.liquidity_badge.put(lp_badge_option.unwrap());
    }

    return output;
}
pub fn add_liquidity_handle_lp_badge(pool: &mut FullRangePool, added_lp_data: Vec<LPBadgeLPUnitData>, existing_liquidity_badge: Option<Proof>, removed_lp_data: Option<Vec<LPBadgeLPUnitData>>) -> Option<Bucket> {
    let mut output: Option<Bucket> = None;

    // let mut lp_badge: NonFungible<LPBadgeData>;
    //let lp_badge_data_lp_data: Vec<LPBadgeLPUnitData>;
    let mut net_change_in_lp_data = Decimal::ZERO;
    if existing_liquidity_badge.is_some() {
        // info!("found liquidity badge proof");
        // badge already exists, modify
        let existing_badge_proof_unwrapped = existing_liquidity_badge.unwrap();
        let checked_proof = existing_badge_proof_unwrapped.check(pool.lp_badge_resource_manager.address());
        let lp_badge: NonFungible<LPBadgeData> = checked_proof.as_non_fungible().non_fungible();
        let mut lp_badge_data = lp_badge.data();
        if pool.pool_type == PoolType::FullRange {
            assert!(removed_lp_data.is_none(), "cannot have value for removed_lp_data for fullrange standard pool");
            // info!("liquidity badge lp_amount: {:?}", badge_data.lp_amount);
            lp_badge_data.lp_data[0].lp_amount = lp_badge_data.lp_data[0].lp_amount + added_lp_data[0].lp_amount;
            net_change_in_lp_data += added_lp_data[0].lp_amount;
            // info!("liquidity badge new lp_amount: {:?}", badge_data.lp_amount);
        }
        else if pool.pool_type == PoolType::Index {
            if removed_lp_data.is_some() {
                let removed_lp_data_unwrapped = removed_lp_data.unwrap();
                for i in 0..removed_lp_data_unwrapped.len() {
                    let mut found_item = false;
                    for x in 0..lp_badge_data.lp_data.len() {
                        if lp_badge_data.lp_data[x].resource_address.unwrap() == removed_lp_data_unwrapped[i].resource_address.unwrap() {
                            assert!(lp_badge_data.lp_data[x].lp_amount >= removed_lp_data_unwrapped[i].lp_amount, "current badge lp amount iks less than the lp amount to remove");
                            lp_badge_data.lp_data[x].lp_amount -= removed_lp_data_unwrapped[i].lp_amount;
                            net_change_in_lp_data -= removed_lp_data_unwrapped[i].lp_amount;
                            found_item = true;
                            break;
                        }
                    }
                    assert!(found_item, "Unable to remove lp amount for a tken that does not exist in the badge lp amounts");
                }
            }
            // merge the new data with the existing one
            for i in 0..added_lp_data.len() {
                let mut found_item = false;
                for x in 0..lp_badge_data.lp_data.len() {
                    if lp_badge_data.lp_data[x].resource_address.unwrap() == added_lp_data[i].resource_address.unwrap() {
                        lp_badge_data.lp_data[x].lp_amount += added_lp_data[i].lp_amount;
                        found_item = true;
                        break;
                    }
                }
                if !found_item {
                    let new_lp_data_item = LPBadgeLPUnitData {
                        resource_address: added_lp_data[i].resource_address,
                        lp_amount: added_lp_data[i].lp_amount
                    };
                    lp_badge_data.lp_data.push(new_lp_data_item);
                }
                net_change_in_lp_data += added_lp_data[i].lp_amount;
            }
        }
        for i in (0..lp_badge_data.lp_data.len()).rev() {
            if lp_badge_data.lp_data[i].lp_amount == Decimal::ZERO {
                lp_badge_data.lp_data.remove(i);
            }
        }
        //lp_badge_data_lp_data = lp_badge_data.lp_data.clone();
        pool.lp_badge_resource_manager.update_non_fungible_data(&lp_badge.local_id(), "lp_data", lp_badge_data.lp_data);
        checked_proof.drop();
    }
    else {
        assert!(removed_lp_data.is_none(), "cannot remove from existing liquidity without providing liquidity badge proof");
        // info!("No lp position badge provided, creating a badge for the new position");
        // no badge exists, mint new one
        let lp_badge_data = LPBadgeData {
            pool_component_address: pool.component_address,
            lp_data: added_lp_data.clone()
        };
        //lp_badge_data_lp_data = lp_badge_data.lp_data.clone();
        net_change_in_lp_data += get_lp_data_total_lp_amount(lp_badge_data.lp_data.clone());
        let lp_badge = pool.lp_badge_resource_manager.mint_ruid_non_fungible(lp_badge_data);
        pool.lp_data.liquidity_providers.push(lp_badge.as_non_fungible().non_fungible_local_id());
        output = Some(lp_badge);
    }
    // pool.lp_data.total_lp_amount = get_lp_data_total_lp_amount(lp_badge_data_lp_data);
    // info!("pool.lp_data.total_lp_amount: {:?}", pool.lp_data.total_lp_amount);
    // pool.lp_data.total_lp_amount += total_new_lp_amount;
    // info!("pool.lp_data.total_lp_amount (new value): {:?}", pool.lp_data.total_lp_amount);
    pool.lp_data.total_lp_amount += net_change_in_lp_data;
    return output;
}

pub fn add_liquidity_token_common_logic(pool: &mut FullRangePool, input: &mut AddLiquidityTokenInput, token_part_index: Option<usize>) {
    if token_part_index.is_some() {
        pool.parts[token_part_index.unwrap()].vault.put(input.liquidity_token.tokens.take(input.liquidity_token.tokens.amount()));
        // pool.parts[token_part_index.unwrap()].assigned_amount = None;
    }
    else {
        let mut new_token_weight: Option<Decimal> = None;
        if pool.pool_type == PoolType::FullRange {
            new_token_weight = None;
        }
        else if pool.pool_type == PoolType::Index {
            new_token_weight = Some(Decimal::ZERO);
        }
        let new_pool_part = PoolPart {
            part_type: PoolPartType::Liquidity,
            vault: Vault::with_bucket(input.liquidity_token.tokens.take(input.liquidity_token.tokens.amount())),
            liquidity_enabled: Some(true),
            liquidity_weight: new_token_weight,        // to be adjusted later
            // liquidity_target_weight: input.liquidity_token.weight,
            assigned_amount: None
        };
        pool.parts.push(new_pool_part);
    }
}

pub fn validate_remove_liquidity_input(pool: &mut FullRangePool, input: &RemoveLiquidityInput) {
    assert!(input.liquidity_badge.resource_address() == pool.lp_badge_resource_manager.address(), "Incorrect liquidity badge provided!");
    assert!(input.liquidity_badge.amount() == Decimal::ONE, "Must provide exactly 1 liquidity badge!");
    if pool.pool_type == PoolType::FullRange {
        assert!(input.remove_tokens.len() == 1, "Must have exactly one remove record in the input for full-Range normal pools!");
        assert!(input.remove_tokens[0].resource_address.is_none(), "Resource address in remove record must be null for full-Range normal pools!");
        assert!(input.remove_tokens[0].remove_percentage > Decimal::ZERO && input.remove_tokens[0].remove_percentage <= Decimal::ONE, "Remove percentage must be between 0 and 1");
    }
    else {
        assert!(input.remove_tokens.len() > 0, "Must have at least one remove record in the input");
        for i in 0..input.remove_tokens.len() {
            assert!(input.remove_tokens[i].resource_address.is_some(), "Resource address in remove records must have value!");
            assert!(input.remove_tokens[i].remove_percentage > Decimal::ZERO && input.remove_tokens[i].remove_percentage <= Decimal::ONE, "Remove percentage must be between 0 and 1");
            let token_part_index = get_token_part_index(&pool.parts, input.remove_tokens[i].resource_address.unwrap(), PoolPartType::Liquidity);
            assert!(token_part_index.is_some(), "Token {:?} does not exist in the pool", input.remove_tokens[i].resource_address.unwrap());
            
            let non_fungible: NonFungible<LPBadgeData> = input.liquidity_badge.as_non_fungible().non_fungible();
            let badge_data = non_fungible.data();
            let lp_resource_index = get_lp_resource_index(&badge_data.lp_data, input.remove_tokens[i].resource_address.unwrap());
            assert!(lp_resource_index.is_some(), "User does not have liquidity in the requested token {:?}", input.remove_tokens[i].resource_address.unwrap());
        }
        if !pool.index_pool_options.unwrap().enable_weights_changing {
            // all liquidity tokens resource addresses must exist in the input
            for y in 0..pool.parts.len() {
                if pool.parts[y].part_type == PoolPartType::Liquidity {
                    let mut found_token = false;
                    for i in 0..input.remove_tokens.len() {
                        if input.remove_tokens[i].resource_address.unwrap() == pool.parts[y].vault.resource_address() {
                            found_token = true;
                            break;
                        }
                    }
                    assert!(found_token, "the pool does not allow weights changing, so must remove liquidity from all tokens");
                }
            }
        }
    }
}
pub fn swap_initial_assertions(pool: &FullRangePool, mut input: SwapInput) ->
(
    SwapInput,              // input
    SwapInputTokens,        // swap_tokens
    usize,                  // input_pool_part_index
    usize                   // output_pool_part_index
) {
    assert!(input.input_tokens.len() > 0, "No tokens to swap!");
    let mut swap_tokens_option_index: Option<usize> = None;
    for i in 0..input.input_tokens.len() {
        if input.input_tokens[i].swap_type == SwapInputTokensType::Swap {
            assert!(swap_tokens_option_index.is_none(), "Only one amount of the same token can be swapped!");
            swap_tokens_option_index = Some(i);
        }
    }
    assert!(swap_tokens_option_index.is_some(), "No tokens to swap!");
    let swap_tokens = input.input_tokens.remove(swap_tokens_option_index.unwrap());
    let input_pool_part_index_option = get_token_part_index(&pool.parts, swap_tokens.tokens.resource_address(), PoolPartType::Liquidity);
    assert!(input_pool_part_index_option.is_some(), "Incorrect input token!");
    let input_pool_part_index = input_pool_part_index_option.unwrap();
    assert!(pool.parts[input_pool_part_index].vault.amount() > Decimal::ZERO, "Incorrect input token!");
    assert!(pool.parts[input_pool_part_index].liquidity_enabled.unwrap(), "Input token liquidity is disabled!");
    let output_pool_part_index_option = get_token_part_index(&pool.parts, input.required_output.resource_address, PoolPartType::Liquidity);
    assert!(output_pool_part_index_option.is_some(), "Incorrect output token!");
    let output_pool_part_index = output_pool_part_index_option.unwrap();
    assert!(pool.parts[output_pool_part_index].vault.amount() > Decimal::ZERO, "Incorrect output token!");
    assert!(pool.parts[output_pool_part_index].liquidity_enabled.unwrap(), "Output token liquidity is disabled!");
    assert!(swap_tokens.tokens.resource_address() != input.required_output.resource_address, "Input token must be different than desired token");
    if input.required_output.exact_amount.is_some() {
        assert!(input.required_output.exact_amount.unwrap() > Decimal::ZERO, "cannot require exact amount less than or equal to 0");
    }
    // // // info!("All assertions passed, proceeding to swap!");
    // // info!(
    //     "current balances are {} of token {:?} and {} of token {:?}",
    //     pool.parts[input_pool_part_index].vault.amount(),
    //     pool.parts[input_pool_part_index].vault.resource_address(),
    //     pool.parts[output_pool_part_index].vault.amount(),
    //     pool.parts[output_pool_part_index].vault.resource_address()
    // );
    (input, swap_tokens, input_pool_part_index, output_pool_part_index)
}
pub fn swap(pool: &mut FullRangePool, input: SwapInput, settings: Settings) ->
    (
        SwapOutput,      // swap output
        Vec<Bucket>,      // treasury tokens
        Vec<Bucket>         // package owner tokens
    )
{          
    let liquidity_mining_rewards_liquidity_providers_multiplier = settings.get_setting(basic_data::SETTINGS_LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER_KEY.to_string()).unwrap().value.parse::<usize>().unwrap();
    
    let initial_result = swap_initial_assertions(pool, input);
    // info!("initial assertions passed!");

    let mut input = initial_result.0;
    let mut swap_tokens = initial_result.1;
    let input_pool_part_index = initial_result.2;
    let output_pool_part_index = initial_result.3;

    let mut output = SwapOutput { tokens: Vec::new() };
    let mut fees_to_collect: Vec<(FeeRule, Bucket)>;

    let input_tokens_final_amount: Decimal;
    let output_tokens_final_amount: Decimal;

    let mut event_swap_from_amount = swap_tokens.tokens.amount();
    
    if input.required_output.exact_amount.is_none() {
        let values_after_fees = deduct_fees(&pool, swap_tokens, input, None);
        swap_tokens = values_after_fees.0;
        input = values_after_fees.1;
        fees_to_collect = values_after_fees.2;
        let input_tokens_amount = swap_tokens.tokens.amount();

        let mut output_return_amount: Decimal;

        if pool.pool_type == PoolType::FullRange {
            output_return_amount = crate::full_range_pool::full_range_pool_logic::out_given_in(pool.parts[input_pool_part_index].vault.amount(), pool.parts[output_pool_part_index].vault.amount(), input_tokens_amount);
        }
        else {
            output_return_amount = crate::full_range_pool::index_pool_logic::out_given_in(pool.parts[input_pool_part_index].vault.amount(), pool.parts[input_pool_part_index].liquidity_weight.unwrap(), pool.parts[output_pool_part_index].vault.amount(), pool.parts[output_pool_part_index].liquidity_weight.unwrap(), input_tokens_amount);
        }
        output_return_amount = pool.parts[output_pool_part_index].vault.resource_manager().amount_for_withdrawal(output_return_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
    
        input_tokens_final_amount = input_tokens_amount;
        output_tokens_final_amount = output_return_amount;
    }
    else {
        let mut desired_output_amount = input.required_output.exact_amount.unwrap();
        desired_output_amount = pool.parts[output_pool_part_index].vault.resource_manager().amount_for_withdrawal(desired_output_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
        // info!("exact output amount provided {}", desired_output_amount);
        assert!(desired_output_amount < pool.parts[output_pool_part_index].vault.amount(), "The pool does not have enough liquidity to satisfy the required exact amount");

        let mut input_token_required_amount: Decimal;
        if pool.pool_type == PoolType::FullRange {
            input_token_required_amount = crate::full_range_pool::full_range_pool_logic::in_given_out(pool.parts[input_pool_part_index].vault.amount(), pool.parts[output_pool_part_index].vault.amount(), desired_output_amount);
        }
        else {
            input_token_required_amount = crate::full_range_pool::index_pool_logic::in_given_out(pool.parts[input_pool_part_index].vault.amount(), pool.parts[input_pool_part_index].liquidity_weight.unwrap(), pool.parts[output_pool_part_index].vault.amount(), pool.parts[output_pool_part_index].liquidity_weight.unwrap(), desired_output_amount);
        }

        input_token_required_amount = pool.parts[input_pool_part_index].vault.resource_manager().amount_for_withdrawal(input_token_required_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));

        let values_after_fees = deduct_fees(&pool, swap_tokens, input, Some(input_token_required_amount));
        swap_tokens = values_after_fees.0;
        input = values_after_fees.1;
        fees_to_collect = values_after_fees.2;
        assert!(swap_tokens.tokens.amount() >= input_token_required_amount, "input amount not sufficient for required exactly amount, you need at least {:?} not including fees", input_token_required_amount);
    
        input_tokens_final_amount = input_token_required_amount;
        output_tokens_final_amount = desired_output_amount;

        event_swap_from_amount -= swap_tokens.tokens.amount() - input_tokens_final_amount;     // this value includes fees
    }
    let event_swap_to_amount = output_tokens_final_amount;
    pool.parts[input_pool_part_index].vault.put(swap_tokens.tokens.take(input_tokens_final_amount));
    output.tokens.push(pool.parts[output_pool_part_index].vault.take(output_tokens_final_amount));
    output.tokens.push(swap_tokens.tokens);
    let liquidity_mining_token_amount:Decimal;
    liquidity_mining_token_amount = get_swap_liquidity_mining_token_amount(pool, pool.parts[input_pool_part_index].vault.resource_address(), input_tokens_final_amount, pool.parts[output_pool_part_index].vault.resource_address(), output_tokens_final_amount);

    // returning remaining tokens
    while input.input_tokens.len() > 0 {
        let input_wrapper = input.input_tokens.remove(0);
        output.tokens.push(input_wrapper.tokens);
    }

    // minting liquidity mining rewarding token (1 for trader, multiplier for liquidity providers)
    // // // info!("minting liquidity mining rewarding token (1 for trader, multiplier for liquidity providers)");
    // // // info!("minting amount (trader): {}", liquidity_mining_token_amount);
    // // // info!("minting amount (liquidity providers): {}", liquidity_mining_token_amount * basic_data::LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER);
    let mut lm_tokens = pool.liquidity_mining_token_resource_manager.mint(liquidity_mining_token_amount * (1 + liquidity_mining_rewards_liquidity_providers_multiplier));
    output.tokens.push(lm_tokens.take(liquidity_mining_token_amount));
    // should store same amount * multiplier to liquidity providers
    //let liquidity_providers_mining_rewards_amount = liquidity_mining_token_amount * shared::LIQUIDITY_MINING_REWARDS_LIQUIDITY_PROVIDERS_MULTIPLIER;
    //let liquidity_providers_mining_rewards = pool.liquidity_mining_token_resource_manager.mint(liquidity_providers_mining_rewards_amount);
    let dummy_fee_rule = FeeRule {
        rule_type: FeeRuleType::Fixed,
        resource_address: Some(pool.liquidity_mining_token_resource_manager.address()),
        value: Decimal::ZERO,
        collection_strategy: FeeRuleCollectionStrategy::AddToLiquidityMiningRewards
    };
    fees_to_collect.push((dummy_fee_rule, lm_tokens));

    let (treasury_tokens, package_owner_tokens) = collect_fees(pool, fees_to_collect);

    for _i in 0..output.tokens.len() {
        //  // // info!("returning {} {:?} to caller", output.tokens[i].amount(), output.tokens[i].resource_address())
    }
    
    Runtime::emit_event(PlanetSwapEvent {
        pool_address: pool.component_address,
        from_token: pool.parts[input_pool_part_index].vault.resource_address(),
        from_amount: event_swap_from_amount,
        to_token: pool.parts[output_pool_part_index].vault.resource_address(),
        to_amount: event_swap_to_amount
    });

    return (output, treasury_tokens, package_owner_tokens);
}

fn deduct_fees(pool: &FullRangePool, mut swap_tokens: SwapInputTokens, mut fees_tokens: SwapInput, new_swap_amount: Option<Decimal>) -> 
(
    SwapInputTokens,  // remaining swap tokens
    SwapInput,  // remaining fee tokens
    Vec<(FeeRule, Bucket)>             // fees to collect later
) {
    let swap_tokens_original_amount = swap_tokens.tokens.amount();
    let mut fees_to_collect: Vec<(FeeRule, Bucket)> = Vec::new();
    for x in 0..pool.rules.len() {
        match &pool.rules[x] {
            PoolRule::FeeRule(fee_rule) => {
                if fee_rule.rule_type == FeeRuleType::Percentage {
                    if fee_rule.resource_address.is_none() {
                        let swap_amount: Decimal;
                        if new_swap_amount.is_none() {
                            swap_amount = swap_tokens_original_amount
                        }
                        else { swap_amount = new_swap_amount.unwrap() / (Decimal::ONE - fee_rule.value)}
                        let mut fee_amount = swap_amount * fee_rule.value;
                        fee_amount = swap_tokens.tokens.resource_manager().amount_for_withdrawal(fee_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
                        //let net_swap_tokens_amount = swap_tokens_amount - fee_amount;
                        // // // info!("deducting percentage fee {} ({} {:?}) with collection strategy {:?}", fee_rule.value, fee_amount, swap_tokens.tokens.resource_address(), fee_rule.collection_strategy);
                        fees_to_collect.push((*fee_rule, swap_tokens.tokens.take(fee_amount)));
                        // // // info!("remaining amount {} {:?}", swap_tokens.tokens.amount(), swap_tokens.tokens.resource_address());
                    }
                    else {
                        // Means a percentage based on mid-price
                        let spot_price:Decimal;
                        if fee_rule.resource_address.unwrap() == swap_tokens.tokens.resource_address() {
                            spot_price = Decimal::ONE;
                        }
                        else {
                            if pool.pool_type == PoolType::FullRange {
                                spot_price = crate::full_range_pool::full_range_pool_logic::get_token_spot_price(pool, fee_rule.resource_address.unwrap(), swap_tokens.tokens.resource_address());
                            }
                            else {
                                spot_price = crate::full_range_pool::index_pool_logic::get_token_spot_price(pool, fee_rule.resource_address.unwrap(), swap_tokens.tokens.resource_address());
                            }
                        }
                        let mut swap_amount: Decimal;
                        if new_swap_amount.is_none()
                        { swap_amount = swap_tokens_original_amount}
                        else { swap_amount = new_swap_amount.unwrap() /(Decimal::ONE - fee_rule.value)}
                        let mut fee_collected = false;
                        for i in 0..fees_tokens.input_tokens.len() {
                            if fees_tokens.input_tokens[i].tokens.resource_address() == fee_rule.resource_address.unwrap() {
                                let mut fee_amount = swap_amount * fee_rule.value / spot_price;
                                fee_amount = fees_tokens.input_tokens[i].tokens.resource_manager().amount_for_withdrawal(fee_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
                                // // // info!("found fee bucket of {} {:?}", fees_tokens.input_tokens[i].tokens.amount(), fees_tokens.input_tokens[i].tokens.resource_address());
                                // // // info!("deducting percentage fee {} of {} {:?} based on mid-price {} with collection strategy {:?}", fee_rule.value, fee_amount, fee_rule.resource_address.unwrap(), mid_price, fee_rule.collection_strategy);
                                fees_to_collect.push((*fee_rule, fees_tokens.input_tokens[i].tokens.take(fee_amount)));
                                // // // info!("remaining amount {} {:?}", fees_tokens.input_tokens[i].tokens.amount(), fees_tokens.input_tokens[i].tokens.resource_address());
                                fee_collected = true;
                                break;
                            }
                        }
                        if !fee_collected {
                            if swap_tokens.tokens.resource_address() == fee_rule.resource_address.unwrap() {
                                // modify swap_amount to be net_swap_amount only if no exactly amount is specified
                                // if exactly amount is specified, it means swap_amount is alread at it's minimum, can't modify, will try to deduct and the swap will fail if not enough is remaining
                                if !(new_swap_amount.is_none()) {
                                    swap_amount = swap_amount * (Decimal::ONE - fee_rule.value);
                                }
                                let mut fee_amount = swap_amount * fee_rule.value / spot_price;
                                fee_amount = swap_tokens.tokens.resource_manager().amount_for_withdrawal(fee_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
                                // // // info!("deducting percentage fee {} of {} {:?} based on mid-price {} with collection strategy {:?}", fee_rule.value, fee_amount, swap_tokens.tokens.resource_address(), mid_price, fee_rule.collection_strategy);
                                fees_to_collect.push((*fee_rule, swap_tokens.tokens.take(fee_amount)));
                                // // // info!("remaining amount {} {:?}", swap_tokens.tokens.amount(), swap_tokens.tokens.resource_address());
                                fee_collected = true;
                            }
                        }
                        assert!(fee_collected, "failed to deduct percentage fee {} of {:?}, fee tokens not provided", fee_rule.value, fee_rule.resource_address.unwrap());
                    }
                }
                else if fee_rule.rule_type == FeeRuleType::Fixed {
                    let mut fee_amount = fee_rule.value;
                    let mut fee_collected = false;
                    for i in 0..fees_tokens.input_tokens.len() {
                        if fees_tokens.input_tokens[i].tokens.resource_address() == fee_rule.resource_address.unwrap() {
                            fee_amount = fees_tokens.input_tokens[i].tokens.resource_manager().amount_for_withdrawal(fee_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
                            // // // info!("found fee bucket of {} {:?}", fees_tokens.input_tokens[i].tokens.amount(), fees_tokens.input_tokens[i].tokens.resource_address());
                            // // // info!("deducting fixed fee of {} {:?}", fee_amount, fee_rule.resource_address.unwrap());
                            fees_to_collect.push((*fee_rule, fees_tokens.input_tokens[i].tokens.take(fee_amount)));
                            // // // info!("remaining amount {} {:?}", fees_tokens.input_tokens[i].tokens.amount(), fees_tokens.input_tokens[i].tokens.resource_address());
                            fee_collected = true;
                            break;
                        }
                    }
                    if !fee_collected {
                        if swap_tokens.tokens.resource_address() == fee_rule.resource_address.unwrap() {
                            fee_amount = swap_tokens.tokens.resource_manager().amount_for_withdrawal(fee_amount, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointAwayFromZero));
                            // // // info!("deducting fixed fee of {} {:?} from swap tokens", fee_amount, fee_rule.resource_address.unwrap());
                            fees_to_collect.push((*fee_rule, swap_tokens.tokens.take(fee_amount)));
                            // // // info!("remaining amount {} {:?}", swap_tokens.tokens.amount(), swap_tokens.tokens.resource_address());
                            fee_collected = true;
                        }
                    }
                    assert!(fee_collected, "failed to deduct fixed fee of {} {:?}, fee tokens not provided", fee_amount, fee_rule.resource_address.unwrap());
                }
            },
            _ => { }
        }
        
    }
    return (swap_tokens, fees_tokens, fees_to_collect);
}

fn get_swap_liquidity_mining_token_amount(pool: &FullRangePool, swap_from: ResourceAddress, from_amount: Decimal, swap_to: ResourceAddress, to_amount: Decimal) -> Decimal {
    let from_index = get_token_part_index(&pool.parts, swap_from, PoolPartType::Liquidity);
    if from_index.is_none() {
        return Decimal::ZERO;
    }
    let from_pool_size = pool.parts[from_index.unwrap()].vault.amount();
    let trade_percentage_of_pool_size = from_amount / from_pool_size;

    let mut liquidity_providers_mining_rewards_amount = PreciseDecimal::ONE;



    // let mut tokens_count: usize = 1;
    // for i in 0..pool.parts.len() {
    //     if pool.parts[i].part_type == PoolPartType::Liquidity {
    //         tokens_count = tokens_count + 1;
    //         if pool.parts[i].vault.resource_address() == swap_from {
    //             liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount * from_amount;
    //         }
    //         else if pool.parts[i].vault.resource_address() == swap_to {
    //             liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount * to_amount;
    //         }
    //         else {
    //             liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount * trade_percentage_of_pool_size * pool.parts[i].vault.amount();
    //         }
    //     }
    // }
    // for _i in 0..tokens_count-1 {
    //     liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount.checked_sqrt().unwrap();
    // }

    let liquidity_tokens_count = crate::full_range_pool::full_range_pool_logic::get_liquidity_tokens_count(pool);
    for i in 0..pool.parts.len() {
        if pool.parts[i].part_type == PoolPartType::Liquidity {
            if pool.parts[i].vault.resource_address() == swap_from {
                let root = from_amount.checked_nth_root(liquidity_tokens_count as u32).unwrap();
                liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount * root;
            }
            else if pool.parts[i].vault.resource_address() == swap_to {
                let root = to_amount.checked_nth_root(liquidity_tokens_count as u32).unwrap();
                liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount * root;
            }
            else {
                let root = (trade_percentage_of_pool_size * pool.parts[i].vault.amount()).checked_nth_root(liquidity_tokens_count as u32).unwrap();
                liquidity_providers_mining_rewards_amount = liquidity_providers_mining_rewards_amount * root;
            }
        }
    }

    let amount_decimal = Decimal::try_from(liquidity_providers_mining_rewards_amount.checked_round(18, RoundingMode::ToNearestMidpointTowardZero).unwrap()).unwrap();
    return amount_decimal;
}

pub fn collect_fees(pool: &mut FullRangePool, mut fees: Vec<(FeeRule, Bucket)>) ->
    (
        Vec<Bucket>,     // treasury tokens
        Vec<Bucket>         // package owner tokens
    )
{
    let mut treasury_tokens: Vec<Bucket> = vec![];
    let mut package_owner_tokens: Vec<Bucket> = vec![];
    // // // info!("collecting all deducted fees");
    while fees.len() > 0 {
        let fee = fees.remove(0);
        // // // info!("collecting fee: {:?}:{:?}:{:?}", fee.1.resource_address(), fee.0.collection_strategy, fee.1.amount());
        let mut pool_part_index: Option<usize>;
        if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToLiquidity {
            pool_part_index = get_token_part_index(&pool.parts, fee.1.resource_address(), PoolPartType::Liquidity);
            let part = &mut pool.parts[pool_part_index.unwrap()];
            part.vault.put(fee.1);
        }
        else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToTreasury {
            treasury_tokens.push(fee.1)
        }
        else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToPackageOwnerFees {
            package_owner_tokens.push(fee.1)
        }
        else {
            let mut part_type: Option<PoolPartType> = None;
            let mut assigned_amount: Option<Decimal> = None;
            if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToWithdrawableProfits {
                part_type = Some(PoolPartType::LiquidityProvidersFee);
                assigned_amount = Some(Decimal::ZERO);
            }
            else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToPoolManagerFees {
                part_type = Some(PoolPartType::PoolManagerFee);
            }
            else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToPackageOwnerFees {
                part_type = Some(PoolPartType::PackageOwnerFee);
            }
            else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToTreasury {
                part_type = Some(PoolPartType::Treasury);
            }
            else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToRemoveTokensLiquidity {
                part_type = Some(PoolPartType::LiquidityProvidersDueLiquidity);
                assigned_amount = Some(Decimal::ZERO);
            }
            else if fee.0.collection_strategy == FeeRuleCollectionStrategy::AddToLiquidityMiningRewards {
                part_type = Some(PoolPartType::LiquidityMiningRewards);
                assigned_amount = Some(Decimal::ZERO);
            }
            pool_part_index = get_token_part_index(&pool.parts, fee.1.resource_address(), part_type.unwrap());
            if pool_part_index.is_none() {
                // // // info!("no pool part to deposit, creating new pool part: {:?}:{:?}", part_type, fee.1.resource_address());
                let new_part: PoolPart = PoolPart {
                    part_type: part_type.unwrap(),
                    vault: Vault::new(fee.1.resource_address()),
                    liquidity_enabled: None,
                    liquidity_weight: None,
                    // liquidity_target_weight: None,
                    assigned_amount: assigned_amount
                };
                pool.parts.push(new_part);
                pool_part_index = get_token_part_index(&pool.parts, fee.1.resource_address(), part_type.unwrap());
            }
            let part = &mut pool.parts[pool_part_index.unwrap()];
            part.vault.put(fee.1);
        }
    }
    return (treasury_tokens, package_owner_tokens);
}
pub fn disable_liquidity_token(pool: &mut FullRangePool, input: DisableLiquidityTokenInput) -> DisableLiquidityTokenOutput {
    let token_part_index = get_token_part_index(&pool.parts, input.token_address, PoolPartType::Liquidity);
    assert!(token_part_index.is_some(), "Token does not exist in the pool!");
    assert!(pool.parts[token_part_index.unwrap()].liquidity_enabled.unwrap(), "Liquidity token is already disabled!");
    pool.parts[token_part_index.unwrap()].liquidity_enabled = Some(false);
    let output = DisableLiquidityTokenOutput {
        
    };
    return output;
}
pub fn enable_liquidity_token(pool: &mut FullRangePool, input: EnableLiquidityTokenInput) -> EnableLiquidityTokenOutput {
    let token_part_index = get_token_part_index(&pool.parts, input.token_address, PoolPartType::Liquidity);
    assert!(token_part_index.is_some(), "Token does not exist in the pool!");
    assert!(pool.parts[token_part_index.unwrap()].liquidity_enabled.unwrap() == false, "Liquidity token is already enabled!");
    pool.parts[token_part_index.unwrap()].liquidity_enabled = Some(true);
    let output = EnableLiquidityTokenOutput {
        
    };
    return output;
}