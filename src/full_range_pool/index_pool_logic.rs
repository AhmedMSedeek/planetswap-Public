use scrypto::prelude::*;
// use crate::dex_organizer::custom_types::*;
use crate::full_range_pool::custom_types::*;
use crate::full_range_pool::shared_logic::*;
use crate::full_range_pool::full_range_pool::full_range_pool::FullRangePool;
// use crate::shared::custom_types::*;
use scrypto_math::*;
#[path = "../basic_data.rs"] mod basic_data;

pub fn add_liquidity(pool: &mut FullRangePool, input: AddLiquidityInput) -> AddLiquidityOutput {
    let output: AddLiquidityOutput;
    if !pool.index_pool_options.unwrap().enable_weights_changing {
        output = add_liquidity_with_all_tokens_using_minimum_share(pool, input);
    }
    else {
        output = add_liquidity_single_token(pool, input);
    }
    return output;
}
fn add_liquidity_single_token(pool: &mut FullRangePool, mut input: AddLiquidityInput) -> AddLiquidityOutput {
    let mut total_tokens_weights_after_adding: Decimal = Decimal::ONE;
    let mut weights_changes = HashMap::new();
    let mut remaining_tokens: Vec<Bucket>= vec![];
    let mut lp_data: Vec<LPBadgeLPUnitData> = vec![];
    for _x in 0..input.liquidity_tokens.len() {
        let liquidity_token = input.liquidity_tokens.remove(0);
        let token_part_index = get_token_part_index(&pool.parts, liquidity_token.tokens.resource_address(), PoolPartType::Liquidity);
            if token_part_index.is_some() && pool.parts[token_part_index.unwrap()].vault.amount() > Decimal::ZERO {
                let new_tokens_percentage = liquidity_token.tokens.amount() / pool.parts[token_part_index.unwrap()].vault.amount();
                let new_token_weight_increase = new_tokens_percentage * pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap();
                total_tokens_weights_after_adding += new_token_weight_increase;
                weights_changes.insert(token_part_index.unwrap(), new_token_weight_increase);
                let lp_amount = new_token_weight_increase * pool.lp_data.total_lp_amount;
                lp_data.push(LPBadgeLPUnitData{
                    resource_address: Some(liquidity_token.tokens.resource_address()),
                    lp_amount: lp_amount
                });
                pool.parts[token_part_index.unwrap()].vault.put(liquidity_token.tokens);
            }
            else {
                // add tokens to return tokens;
                remaining_tokens.push(liquidity_token.tokens);
            }
    }
    // adjust weights
    let return_bucket_for_weights_changing = adjust_tokens_weights(pool, None, weights_changes, total_tokens_weights_after_adding);
    // mint new liquidity badge or modify provided one
    let lp_badge_option = add_liquidity_handle_lp_badge(pool, lp_data, input.existing_liquidity_badge, None);
    
    let mut output = AddLiquidityOutput {
        return_tokens: remaining_tokens,
        liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    };
    if return_bucket_for_weights_changing.is_some() {
        output.return_tokens.push(return_bucket_for_weights_changing.unwrap());
    }

    if lp_badge_option.is_some() {
        output.liquidity_badge.put(lp_badge_option.unwrap());
    }

    return output;
}

pub fn add_liquidity_token(pool: &mut FullRangePool, mut input: AddLiquidityTokenInput, mut token_part_index: Option<usize>) -> AddLiquidityTokenOutput {
    assign_unassigned_amounts(pool);
    add_liquidity_token_common_logic(pool, &mut input, token_part_index);
    // get new token index because it is most likely None before
    token_part_index = get_token_part_index(&pool.parts, input.liquidity_token.tokens.resource_address(), PoolPartType::Liquidity);
    
    let mut weights_increases: HashMap<usize, Decimal> = HashMap::new();
    let weight_increase: Decimal;
    let total_tokens_weights_after_adding: Decimal;
    if input.change_weight_token_resource_address.is_some() {
        weights_increases.insert(token_part_index.unwrap(), input.liquidity_token.weight.unwrap());
        pool.parts[token_part_index.unwrap()].liquidity_weight = Some(input.liquidity_token.weight.unwrap());
        weight_increase = input.liquidity_token.weight.unwrap();
    }
    else {
        // calculate adjusted weight increase, which is the value needed to be increase so after the weights changing the input weight is reached for the newly added token
        let adjusted_weight_increase = input.liquidity_token.weight.unwrap() * dec!("1") / (dec!("1") - input.liquidity_token.weight.unwrap());
        weights_increases.insert(token_part_index.unwrap(), adjusted_weight_increase);
        weight_increase = adjusted_weight_increase;
    }
    total_tokens_weights_after_adding = Decimal::ONE + weight_increase;
    // adjust weights
    let return_bucket_for_weights_changing = adjust_tokens_weights(pool, input.change_weight_token_resource_address, weights_increases, total_tokens_weights_after_adding);

    let lp_amount_percentage = Decimal::ONE * weight_increase;
    let lp_amount = lp_amount_percentage * pool.lp_data.total_lp_amount;
    let lp_data = vec![
        LPBadgeLPUnitData {
            resource_address: Some(input.liquidity_token.tokens.resource_address()),
            lp_amount: lp_amount
        }
    ];
    let mut removed_lp_data: Option<Vec<LPBadgeLPUnitData>> = None;
    if input.change_weight_token_resource_address.is_some() {
        removed_lp_data = Some(vec![
            LPBadgeLPUnitData {
                resource_address: Some(input.change_weight_token_resource_address.unwrap()),
                lp_amount: lp_amount
            }
        ]);
    }
    let lp_badge_option = add_liquidity_handle_lp_badge(pool, lp_data, input.existing_liquidity_badge, removed_lp_data);
    let mut output = AddLiquidityTokenOutput {
        return_tokens: vec![],
        liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    };
    if return_bucket_for_weights_changing.is_some() {
        output.return_tokens.push(return_bucket_for_weights_changing.unwrap());
    }
    if lp_badge_option.is_some() {
        output.liquidity_badge.put(lp_badge_option.unwrap());
    }
    input.liquidity_token.tokens.drop_empty();
    return output;
}

fn adjust_tokens_weights(pool: &mut FullRangePool, change_weight_token_resource_address: Option<ResourceAddress>, weights_changes: HashMap<usize, Decimal>, total_tokens_weights_after_changing: Decimal)
    -> Option<Bucket>      // returned tokens
{
    let return_bucket: Option<Bucket>;
    if change_weight_token_resource_address.is_some() {
        let change_weight_token_part_index = get_token_part_index(&pool.parts, change_weight_token_resource_address.unwrap(), PoolPartType::Liquidity);
        let total_weights_increases = total_tokens_weights_after_changing - Decimal::ONE;
        assert!(total_weights_increases <= pool.parts[change_weight_token_part_index.unwrap()].liquidity_weight.unwrap(), "Total weights increases cannot be greater than the wight of the given token resource address to remove the weight from!");
        let removed_amount_percentage = total_weights_increases / pool.parts[change_weight_token_part_index.unwrap()].liquidity_weight.unwrap();
        // let removed_amount_percentage = total_weights_increases;
        // info!("removed_amount_percentage: {:?}", removed_amount_percentage);
        let mut amount_to_remove_from_liquidity = pool.parts[change_weight_token_part_index.unwrap()].vault.amount() * removed_amount_percentage;
        amount_to_remove_from_liquidity = pool.parts[change_weight_token_part_index.unwrap()].vault.resource_manager().amount_for_withdrawal(amount_to_remove_from_liquidity, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
        // info!("amount_to_remove_from_liquidity: {:?}", amount_to_remove_from_liquidity);
        return_bucket = Some(pool.parts[change_weight_token_part_index.unwrap()].vault.take(amount_to_remove_from_liquidity));
        let change_weigh_token_new_token_weight = pool.parts[change_weight_token_part_index.unwrap()].liquidity_weight.unwrap() - total_weights_increases;
        // info!("new_token_weight: {:?}", change_weigh_token_new_token_weight);
        pool.parts[change_weight_token_part_index.unwrap()].liquidity_weight = Some(change_weigh_token_new_token_weight);
    }
    else {
        // info!("total_tokens_weights_after_changing: {:?}", total_tokens_weights_after_changing);
        let mut last_liquidity_part_index: usize = 0;
        let mut new_total_weights = Decimal::ZERO;
        for y in 0..pool.parts.len() {
            if pool.parts[y].part_type == PoolPartType::Liquidity {
                let current_weight = pool.parts[y].liquidity_weight.unwrap();
                // info!("current_weight: {:?}", current_weight);
                let weight_change = weights_changes.get(&y).copied().unwrap_or(Decimal::ZERO);
                // info!("weight_change: {:?}", weight_change);
                // if weight_increase != Decimal::ZERO {
                    let new_weight: Decimal;
                    new_weight = (current_weight + weight_change) / total_tokens_weights_after_changing;
                    // info!("new_weight: {:?}", new_weight);
                    pool.parts[y].liquidity_weight = Some(new_weight);
                    new_total_weights += new_weight;
                    // info!("new_total_weights: {:?}", new_total_weights);
                // }
                // else {
                //     new_total_weights += current_weight;
                // }
                last_liquidity_part_index = y;
            }
        }

        if new_total_weights != Decimal::ONE {
            let difference = Decimal::ONE - new_total_weights;
            pool.parts[last_liquidity_part_index].liquidity_weight = Some(pool.parts[last_liquidity_part_index].liquidity_weight.unwrap() + difference);
            // panic!("unable to automatically adjust weights due to rounding issues, to avoid rounding errors, you must include the rounding errors yourself while adding liquidity!");
        }
        return_bucket = None;
    }
    return return_bucket;
}

pub fn remove_liquidity(pool: &mut FullRangePool, input: RemoveLiquidityInput) -> RemoveLiquidityOutput {
    let mut output = RemoveLiquidityOutput {
        return_tokens: vec![],
        liquidity_badge: Bucket::new(pool.lp_badge_resource_manager.address())
    };
    let non_fungible: NonFungible<LPBadgeData> = input.liquidity_badge.as_non_fungible().non_fungible();
    let mut badge_data = non_fungible.data();
    

    let mut minimum_remove_percentage = Decimal::MAX;
    if !pool.index_pool_options.unwrap().enable_weights_changing {
        for i in 0..input.remove_tokens.len() {
            if input.remove_tokens[i].remove_percentage < minimum_remove_percentage {
                minimum_remove_percentage = input.remove_tokens[i].remove_percentage;
            }
        }
        // // remove tokens with minimum percentage
        // for i in 0..input.remove_tokens.len() {
        //     let token_part_index = get_token_part_index(&pool.parts, input.remove_tokens[i].resource_address.unwrap(), PoolPartType::Liquidity);
        //     if token_part_index.is_some() {
        //         let lp_resource_index = get_lp_resource_index(&badge_data.lp_data, input.remove_tokens[i].resource_address.unwrap());
        //         let lp_amount_to_remove = minimum_remove_percentage * badge_data.lp_data[lp_resource_index.unwrap()].lp_amount;
                
        //         let percentage_of_pool = lp_amount_to_remove / pool.lp_data.total_lp_amount;
        //         let percentage_of_token_liquidity = percentage_of_pool * dec!("1") / pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap();
                
        //         // let token_share_of_lp_amount: Decimal = pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap() * pool.lp_data.total_lp_amount;
        //         // let mut lp_amount_to_remove = minimum_remove_percentage * token_share_of_lp_amount;
                

        //         let mut amount_to_take = percentage_of_token_liquidity * pool.parts[token_part_index.unwrap()].vault.amount();
        //         amount_to_take = pool.parts[token_part_index.unwrap()].vault.resource_manager().amount_for_withdrawal(amount_to_take, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
        //         if amount_to_take > Decimal::ZERO {
        //             let bucket = pool.parts[token_part_index.unwrap()].vault.take(amount_to_take);
        //             output.return_tokens.push(bucket);
        //             badge_data.lp_data[lp_resource_index.unwrap()].lp_amount -= lp_amount_to_remove;
        //             // pool.lp_badge_resource_manager.update_non_fungible_data(&non_fungible.local_id(), "lp_data", badge_data.lp_data);
        //         }
        //     }
        // }
    }
    
    let mut total_removed_lp_amount = Decimal::ZERO;
    let mut total_tokens_weights_after_removing: Decimal = Decimal::ONE;
    let mut weights_changes = HashMap::new();
    for i in 0..input.remove_tokens.len() {
        let token_part_index = get_token_part_index(&pool.parts, input.remove_tokens[i].resource_address.unwrap(), PoolPartType::Liquidity);
        let lp_resource_index = get_lp_resource_index(&badge_data.lp_data, input.remove_tokens[i].resource_address.unwrap());
        let percentage_to_remove: Decimal;
        if !pool.index_pool_options.unwrap().enable_weights_changing {
            percentage_to_remove = minimum_remove_percentage;
        }
        else {
            percentage_to_remove = input.remove_tokens[i].remove_percentage;
        }
        let lp_amount_to_remove: Decimal = percentage_to_remove * badge_data.lp_data[lp_resource_index.unwrap()].lp_amount;
        
        let percentage_of_pool = lp_amount_to_remove / pool.lp_data.total_lp_amount;
        let percentage_of_token_liquidity = percentage_of_pool * dec!("1") / pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap();
        
        // let token_share_of_lp_amount: Decimal = pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap() * pool.lp_data.total_lp_amount;
        // let mut lp_amount_to_remove = minimum_remove_percentage * token_share_of_lp_amount;
        
        let mut amount_to_take = percentage_of_token_liquidity * pool.parts[token_part_index.unwrap()].vault.amount();
        amount_to_take = pool.parts[token_part_index.unwrap()].vault.resource_manager().amount_for_withdrawal(amount_to_take, WithdrawStrategy::Rounded(RoundingMode::ToNearestMidpointTowardZero));
        
        if amount_to_take > Decimal::ZERO {
            let bucket = pool.parts[token_part_index.unwrap()].vault.take(amount_to_take);
            output.return_tokens.push(bucket);
            badge_data.lp_data[lp_resource_index.unwrap()].lp_amount -= lp_amount_to_remove;
            // pool.lp_badge_resource_manager.update_non_fungible_data(&non_fungible.local_id(), "lp_data", badge_data.lp_data);
        }
        total_removed_lp_amount += lp_amount_to_remove;

        if pool.index_pool_options.unwrap().enable_weights_changing {
            // info!("percentage_of_token_liquidity: {:?}", percentage_of_token_liquidity);
            let mut new_token_weight_decrease = percentage_of_token_liquidity * pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap();
            if pool.parts[token_part_index.unwrap()].vault.amount() == Decimal::ZERO {
                // this means we actually removed 100% of the token liquidity, modify new_token_weight_decrease to be total token weight to fix rounding errors
                new_token_weight_decrease = pool.parts[token_part_index.unwrap()].liquidity_weight.unwrap();
            }
            // info!("new_token_weight_decrease: {:?}", new_token_weight_decrease);
            total_tokens_weights_after_removing -= new_token_weight_decrease;
            weights_changes.insert(token_part_index.unwrap(), -new_token_weight_decrease);
        }
        
    }
    if pool.index_pool_options.unwrap().enable_weights_changing {
        let return_bucket_for_weights_changing = adjust_tokens_weights(pool, None, weights_changes, total_tokens_weights_after_removing);
        if return_bucket_for_weights_changing.is_some() {
            output.return_tokens.push(return_bucket_for_weights_changing.unwrap());
        }
    }
    pool.lp_data.total_lp_amount -= total_removed_lp_amount;
    for i in (0..badge_data.lp_data.len()).rev() {
        if badge_data.lp_data[i].lp_amount == Decimal::ZERO {
            badge_data.lp_data.remove(i);
        }
    }
    if badge_data.lp_data.len() == 0 {
        input.liquidity_badge.burn();
    } 
    else {
        pool.lp_badge_resource_manager.update_non_fungible_data(&non_fungible.local_id(), "lp_data", badge_data.lp_data);
        output.return_tokens.push(input.liquidity_badge);
    }
    return output;
}



pub fn out_given_in(in_token_balance: Decimal, in_token_weight: Decimal, out_token_balance: Decimal, out_token_weight: Decimal, in_token_amount: Decimal) -> Decimal {
    let mut internal_calc = in_token_balance / (in_token_balance + in_token_amount) ;
    let power = in_token_weight / out_token_weight;
    
    internal_calc = internal_calc.pow(power).unwrap();
    // let a = pdec!("2.54").pow(pdec!("2.54"));
    // internal_calc = scrypto_math::PowerDecimal::pow(&internal_calc, power);
    internal_calc = Decimal::ONE - internal_calc;
    internal_calc = out_token_balance * internal_calc;

    // let out_token_amount= Decimal::try_from(internal_calc.checked_round(18, RoundingMode::ToNearestMidpointTowardZero).unwrap()).unwrap();
    let out_token_amount = internal_calc;
    return out_token_amount;
}
pub fn in_given_out(in_token_balance: Decimal, in_token_weight: Decimal, out_token_balance: Decimal, out_token_weight: Decimal, out_token_amount: Decimal) -> Decimal {
    let mut internal_calc = out_token_balance / (out_token_balance - out_token_amount) ;
    let power = out_token_weight / in_token_weight;
    internal_calc = internal_calc.pow(power).unwrap();
    internal_calc = internal_calc - Decimal::ONE;
    internal_calc = in_token_balance * internal_calc;

    // let in_token_amount= Decimal::try_from(internal_calc.checked_round(18, RoundingMode::ToNearestMidpointAwayFromZero).unwrap()).unwrap();
    let in_token_amount = internal_calc;
    return in_token_amount;
}

pub fn get_token_spot_price(pool: &FullRangePool, token_resource_address:ResourceAddress, reference_token_resource_address: ResourceAddress) -> Decimal {
    let token_index = get_token_part_index(&pool.parts, token_resource_address, PoolPartType::Liquidity);
    assert!(!(token_index.is_none()), "Unexpected Error: could not find liquidity for token {:?} while trying to find mid-price", token_resource_address);
    let reference_token_index = get_token_part_index(&pool.parts, reference_token_resource_address, PoolPartType::Liquidity);
    assert!(!(reference_token_index.is_none()), "Unexpected Error: could not find liquidity for reference token {:?} while trying to find mid-price", token_resource_address);

    let token_balance = pool.parts[token_index.unwrap()].vault.amount();
    let token_weight = pool.parts[token_index.unwrap()].liquidity_weight.unwrap();
    let reference_token_balance = pool.parts[reference_token_index.unwrap()].vault.amount();
    let reference_token_weight = pool.parts[reference_token_index.unwrap()].liquidity_weight.unwrap();

    let spot_price = (reference_token_balance / reference_token_weight) / (token_balance / token_weight);
    return spot_price;
}
