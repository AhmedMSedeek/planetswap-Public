# reset, publish, create test tokens
resim reset
$command_output=resim new-account
$env:account=$command_output | Where-Object { $_ -match "Account component address:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$env:owner_badge=$command_output | Where-Object { $_ -match "Owner badge:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
#$command_output=resim new-simple-badge --name "Package Owner Badge"
#$env:owner_badge=$command_output | Where-Object { $_ -match "NFAddress" } | ForEach-Object { $_.Split(" ")[1] }

$env:xrd="resource_sim1tknxxxxxxxxxradxrdxxxxxxxxx009923554798xxxxxxxxxakj8n3"
$command_output=resim publish .
$env:package=$command_output | Where-Object { $_ -match "New Package:" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
# $command_output=resim new-token-fixed --name "Test Token" --symbol "Test" 1000000
# $env:test_token=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
# $command_output=resim new-token-fixed --name "Test Token 2" --symbol "Test2" 1000000
# $env:test_token2=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
# $command_output=resim new-token-fixed --name "Test Token 3" --symbol "Test3" 1000000
# $env:test_token3=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }

$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token2=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token3=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token4=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token5=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token6=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token7=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token8=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token9=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$command_output=resim run .\popular_manifests\create_token_divisibility_8.rtm
$env:test_token10=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Tuple" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }


# create pool
$command_output=resim run .\manifests\create_pool.rtm
$env:component=$command_output | Where-Object { $_ -match "component:" -And $_ -NotMatch "Address" } | ForEach-Object { $_.Split(":")[1].Replace(" ", "") }
$resources=$command_output | Where-Object { $_ -match "resource:" -And $_ -NotMatch "Address" }
$env:lp_badge=$resources.Split(":")[1].Replace(" ", "")
$non_fungible_ids=$command_output | Where-Object { $_ -match "change:" -And $_ -match "{" }
$env:lp_badge_id=$non_fungible_ids.Split(":")[1].Replace(" ", "").Replace("+{{", "{").Replace("}},-{}", "}")
# For private pools only
$env:pool_manager=$resources.Split(":")[5].Replace(" ", "")
$env:pool_manager_badge_id=$non_fungible_ids.Split(":")[3].Replace(" ", "").Replace("+{{", "{").Replace("}},-{}", "}")
$env:pool_member=$resources.Split(":")[7].Replace(" ", "")
$env:pool_member_badge_id=$non_fungible_ids.Split(":")[5].Replace(" ", "").Replace("+{{", "{").Replace("}},-{}", "}")

$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status

# Pool details
# resim call-method $env:component pool_details
# assign_unassigned_fees
# resim call-method $env:component assign_unassigned_amounts

# swap
$command_output=resim run .\manifests\swap.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# add liquidity
$command_output=resim run .\manifests\add_liquidity.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# remove liquidity
$command_output=resim run .\manifests\remove_liquidity.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# add liquidity token
$command_output=resim run .\manifests\add_liquidity_token.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# remove liquidity token
$command_output=resim run .\manifests\remove_liquidity_token.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# disable liquidity token
$command_output=resim run .\manifests\disable_liquidity_token.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# enable liquidity token
$command_output=resim run .\manifests\enable_liquidity_token.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# withdraw removed tokens liquidity
$command_output=resim run .\manifests\withdraw_removed_tokens_liquidity.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status:" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# create member badge
$command_output=resim run .\manifests\create_member_badge.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# withdraw member collected fees
$command_output=resim run .\manifests\withdraw_collected_fees.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# withdraw liquidity mining rewards
$command_output=resim run .\manifests\withdraw_liquidity_mining_rewards.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# withdraw manager collected fees
$command_output=resim run .\manifests\withdraw_manager_collected_fees.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# withdraw package owner collected fees
$command_output=resim run .\manifests\withdraw_package_owner_collected_fees.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# withdraw treasury balance
$command_output=resim run .\manifests\withdraw_treasury_balance.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# add rule
$command_output=resim run .\manifests\add_rule.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs

# remove rule
$command_output=resim run .\manifests\remove_rule.rtm
$transaction_status=$command_output | Where-Object { $_ -match "Transaction Status" }
$transaction_status
# $command_output_logs=$command_output | Where-Object { $_ -match " \[" } | ForEach-Object { $_.Remove(0, 7) }
# $command_output_logs














# $split_string=[string[]]@("[DEBUG]")
# $command_debug_output=$command_output | Where-Object { $_ -match "DEBUG" } | ForEach-Object { "[DEBUG]" + $_.Split($split_string, [System.StringSplitOptions]::RemoveEmptyEntries)[1] }
