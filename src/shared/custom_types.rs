use scrypto::prelude::*;

#[derive(ScryptoSbor, PartialEq, Debug, Copy, Clone)]
pub enum FeeRuleType {
    Percentage,
    Fixed
}
#[derive(ScryptoSbor, PartialEq, Debug, Copy, Clone)]
pub enum FeeRuleCollectionStrategy {
    AddToLiquidity,
    AddToWithdrawableProfits,
    AddToPoolManagerFees,
    AddToPackageOwnerFees,
    AddToTreasury,
    AddToRemoveTokensLiquidity,
    AddToLiquidityMiningRewards
}
#[derive(ScryptoSbor, Copy, Clone, Debug)]
pub struct FeeRule {
    pub rule_type: FeeRuleType,
    pub value: Decimal,
    pub resource_address: Option<ResourceAddress>,
    pub collection_strategy: FeeRuleCollectionStrategy
}
#[derive(ScryptoSbor, Debug)]
pub enum PoolRule {
    FeeRule(FeeRule),
    // FixedPointRule(FixedPointRule),
    Custom(String)
}
#[derive(ScryptoSbor, ScryptoEvent)]
pub struct PlanetSwapEvent {
    pub pool_address: ComponentAddress,
    pub from_token: ResourceAddress,
    pub from_amount: Decimal,
    pub to_token: ResourceAddress,
    pub to_amount: Decimal
}