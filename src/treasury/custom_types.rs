use scrypto::prelude::*;
// use crate::treasury::treasury::treasury::Treasury;
#[derive(ScryptoSbor)]
pub struct TreasuryInitializationInput {
    
}
#[derive(ScryptoSbor)]
pub struct TreasuryInitializationOutput {
    pub component: Global<crate::full_range_pool::full_range_pool::full_range_pool::Treasury>
}
#[derive(ScryptoSbor)]
pub struct DepositInput {
    pub tokens: Vec<Bucket>
}
#[derive(ScryptoSbor)]
pub struct DepositOutput {
    
}
#[derive(ScryptoSbor)]
pub struct WithdrawInputRequiredToken {
    pub token_address: ResourceAddress,
    pub amount: Decimal
}
#[derive(ScryptoSbor)]
pub struct WithdrawInput {
    pub required_tokens: Vec<WithdrawInputRequiredToken>
}
#[derive(ScryptoSbor)]
pub struct WithdrawOutput {
    pub tokens: Vec<Bucket>
}