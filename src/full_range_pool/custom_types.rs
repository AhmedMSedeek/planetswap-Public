use scrypto::prelude::*;
// use crate::full_range_pool::full_range_pool::full_range_pool::FullRangePool;
use crate::shared::custom_types::*;


#[derive(ScryptoSbor)]
pub struct NewLiquidityItem {
    pub tokens: Bucket,
    pub weight: Option<Decimal>      // present only for index pools and only for initial liquidity when creating a new pool or when adding new liquidity token to the pool
}

#[derive(ScryptoSbor)]
pub struct PoolInitializationInput {
    pub pool_name: String,
    pub initial_liquidity: Vec<NewLiquidityItem>,
    pub pool_type: PoolType,
    pub liquidity_type: PoolLiquidityType,
    pub rules: Vec<PoolRule>,
    pub index_pool_options: Option<IndexPoolOptions>
}

#[derive(ScryptoSbor, PartialEq, Copy, Clone, Debug)]
pub enum PoolLiquidityType {
    Private,
    Public
}

#[derive(ScryptoSbor, PartialEq, Copy, Clone, Debug)]
pub enum PoolType {
    FullRange,
    Index
}

#[derive(ScryptoSbor, PartialEq, Copy, Clone, Debug)]
pub enum PoolPartType {
    Liquidity,
    LiquidityProvidersFee,
    PoolManagerFee,
    PackageOwnerFee,
    Treasury,
    LiquidityProvidersDueLiquidity,
    LiquidityMiningRewards
}

#[derive(ScryptoSbor, Copy, Clone)]
pub struct IndexPoolOptions {
    pub enable_weights_changing: bool
    // pub enable_gradual_weight_adjustment: bool,
    // pub enable_auto_weights_tweeking: bool
}

#[derive(ScryptoSbor, Debug)]
pub struct PoolPart {
    pub part_type: PoolPartType,
    pub vault: Vault,
    // has value only when part_type = liquidity
    pub liquidity_enabled: Option<bool>,

    // Index Pool Options
    pub liquidity_weight: Option<Decimal>,
    // pub liquidity_target_weight: Option<Decimal>,

    // has value only when PoolPartType = Fee OR PoolPartType = WithdrawableLiquidity
    pub assigned_amount: Option<Decimal>
}

#[derive(ScryptoSbor)]
pub struct LPsInternalData {
    pub liquidity_providers: Vec<NonFungibleLocalId>,
    pub liquidity_providers_due_amounts: KeyValueStore<NonFungibleLocalId, Vec<LPDueAmount>>,
    pub total_lp_amount: Decimal
}

#[derive(ScryptoSbor, PartialEq, Debug)]
pub enum LPDueAmountType {
    Fees,
    Liquidity,
    LiquidityMiningRewards
}
#[derive(ScryptoSbor, Debug)]
pub struct LPDueAmount {
    pub due_amount_type: LPDueAmountType,
    pub resource_address: ResourceAddress,
    pub amount: Decimal
}
#[derive(ScryptoSbor, NonFungibleData)]
pub struct LPBadgeData {
    pub pool_component_address: ComponentAddress,
    #[mutable]
    pub lp_data: Vec<LPBadgeLPUnitData>,
}
#[derive(ScryptoSbor, Copy, Clone)]
pub struct LPBadgeLPUnitData {
    pub resource_address: Option<ResourceAddress>,
    pub lp_amount: Decimal
}
#[derive(ScryptoSbor, NonFungibleData)]
pub struct PoolManagerBadgeData {
    pub pool_component_address: ComponentAddress,
}
#[derive(ScryptoSbor, NonFungibleData)]
pub struct PoolMemberBadgeData {
    pub pool_component_address: ComponentAddress,
}
#[derive(ScryptoSbor)]
pub struct PoolInitializationOutput {
    pub component: Global<super::full_range_pool::full_range_pool::FullRangePool>,
    pub badges: Vec<Bucket>
}
#[derive(ScryptoSbor, PartialEq)]
pub enum SwapInputTokensType {
    Swap,
    Fee
}
#[derive(ScryptoSbor)]
pub struct SwapInputTokens {
    pub swap_type: SwapInputTokensType,
    pub tokens: Bucket
}
#[derive(ScryptoSbor)]
pub struct SwapInput {
    pub input_tokens: Vec<SwapInputTokens>,
    pub required_output: SwapRequiredOutput
}
#[derive(ScryptoSbor)]
pub struct SwapRequiredOutput {
    pub resource_address: ResourceAddress,
    pub exact_amount: Option<Decimal>
}
#[derive(ScryptoSbor)]
pub struct SwapOutput {
    pub tokens: Vec<Bucket>
}
#[derive(ScryptoSbor)]
pub struct AddLiquidityInput {
    pub liquidity_tokens: Vec<NewLiquidityItem>,
    pub existing_liquidity_badge: Option<Proof>
}
#[derive(ScryptoSbor)]
pub struct AddLiquidityOutput {
    pub return_tokens: Vec<Bucket>,
    pub liquidity_badge: Bucket
}
#[derive(ScryptoSbor)]
pub struct RemoveLiquidityItem {
    pub resource_address: Option<ResourceAddress>,
    pub remove_percentage: Decimal,
}
#[derive(ScryptoSbor)]
pub struct RemoveLiquidityInput {
    pub liquidity_badge: Bucket,
    // pub remove_percentage: Decimal,
    pub remove_tokens: Vec<RemoveLiquidityItem>
}
#[derive(ScryptoSbor)]
pub struct RemoveLiquidityOutput {
    pub return_tokens: Vec<Bucket>,
    pub liquidity_badge: Bucket
}
#[derive(ScryptoSbor)]
pub struct WithdrawFeesInput {
    pub liquidity_badge_proof: Proof
}
#[derive(ScryptoSbor, PartialEq)]
pub struct WithdrawFeesOutput {
    pub return_tokens: Vec<Bucket>
}
#[derive(ScryptoSbor)]
pub struct WithdrawRemovedTokensLiquidityInput {
    pub liquidity_badge_proof: Proof
}
#[derive(ScryptoSbor, PartialEq)]
pub struct WithdrawRemovedTokensLiquidityOutput {
    pub return_tokens: Vec<Bucket>
}
#[derive(ScryptoSbor)]
pub struct WithdrawLiquidityMiningRewardsInput {
    pub liquidity_badge_proof: Proof
}
#[derive(ScryptoSbor, PartialEq)]
pub struct WithdrawLiquidityMiningRewardsOutput {
    pub return_tokens: Vec<Bucket>
}
#[derive(ScryptoSbor)]
pub struct CreateMemberBadgeInput {
    
}
#[derive(ScryptoSbor)]
pub struct CreateMemberBadgeOutput {
    pub member_badge: Bucket
}
#[derive(ScryptoSbor)]
pub struct WithdrawManagerFeesInput {
    
}
#[derive(ScryptoSbor)]
pub struct WithdrawManagerFeesOutput {
    pub return_tokens: Vec<Bucket>
}
#[derive(ScryptoSbor)]
pub struct WithdrawPackageOwnerFeesInput {
    
}
#[derive(ScryptoSbor)]
pub struct WithdrawPackageOwnerFeesOutput {
    pub return_tokens: Vec<Bucket>
}

#[derive(ScryptoSbor)]
pub struct WithdrawTreasuryBalanceInput {
    
}
#[derive(ScryptoSbor)]
pub struct WithdrawTreasuryBalanceOutput {
    pub return_tokens: Vec<Bucket>
}

#[derive(ScryptoSbor)]
pub struct AddPoolRuleInput {
    pub rule: PoolRule
}
#[derive(ScryptoSbor)]
pub struct AddPoolRuleOutput {
    
}
#[derive(ScryptoSbor)]
pub struct RemovePoolRuleInput {
    pub rule_index: usize
}
#[derive(ScryptoSbor)]
pub struct RemovePoolRuleOutput {
    
}
#[derive(ScryptoSbor)]
pub struct AddLiquidityTokenInput {
    pub liquidity_token: NewLiquidityItem,
    pub change_weight_token_resource_address: Option<ResourceAddress>,
    pub existing_liquidity_badge: Option<Proof>
}
#[derive(ScryptoSbor)]
pub struct AddLiquidityTokenOutput {
    pub return_tokens: Vec<Bucket>,
    pub liquidity_badge: Bucket
}
#[derive(ScryptoSbor)]
pub struct RemoveLiquidityTokenInput {
    pub token_address: ResourceAddress
}
#[derive(ScryptoSbor)]
pub struct RemoveLiquidityTokenOutput {
    
}
#[derive(ScryptoSbor)]
pub struct DisableLiquidityTokenInput {
    pub token_address: ResourceAddress
}
#[derive(ScryptoSbor)]
pub struct DisableLiquidityTokenOutput {
    
}
#[derive(ScryptoSbor)]
pub struct EnableLiquidityTokenInput {
    pub token_address: ResourceAddress
}
#[derive(ScryptoSbor)]
pub struct EnableLiquidityTokenOutput {
    
}



