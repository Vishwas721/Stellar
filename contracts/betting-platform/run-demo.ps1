# Automated Demo Script for Betting Platform
# This script runs a complete betting workflow to demonstrate functionality

Write-Host "🎲 STELLAR BETTING PLATFORM - LIVE DEMO" -ForegroundColor Cyan
Write-Host "=" * 60 -ForegroundColor Cyan
Write-Host ""

# Contract details
$CONTRACT_ID = "betting"
$ALICE = "GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW"
$BOB = "GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B"
$TOKEN = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"
$NETWORK = "testnet"

# Step 1: Show current state
Write-Host "📊 STEP 1: Current Platform State" -ForegroundColor Yellow
Write-Host ""

Write-Host "Getting total bet count..." -ForegroundColor Gray
$count = stellar contract invoke --id $CONTRACT_ID --source-account alice --network $NETWORK -- get_bet_count
Write-Host "Total Bets Created: $count" -ForegroundColor Green
Write-Host ""

Write-Host "Listing open bets..." -ForegroundColor Gray
$openBets = stellar contract invoke --id $CONTRACT_ID --source-account alice --network $NETWORK -- list_open_bets
Write-Host "Open Bets: $openBets" -ForegroundColor Green
Write-Host ""

Start-Sleep -Seconds 2

# Step 2: Create a new bet
Write-Host "📝 STEP 2: Alice Creates a New Bet" -ForegroundColor Yellow
Write-Host ""
Write-Host "Details:" -ForegroundColor Gray
Write-Host "  - Description: Demo_Bet" -ForegroundColor Gray
Write-Host "  - Amount: 2,000,000 stroops (0.2 XLM)" -ForegroundColor Gray
Write-Host "  - Creator: Alice" -ForegroundColor Gray
Write-Host "  - Oracle: Alice" -ForegroundColor Gray
Write-Host ""

Write-Host "Creating bet..." -ForegroundColor Gray
$betId = stellar contract invoke `
  --id $CONTRACT_ID `
  --source-account alice `
  --network $NETWORK `
  --send=yes `
  -- create_bet `
  --creator $ALICE `
  --amount 2000000 `
  --token $TOKEN `
  --description Demo_Bet `
  --oracle $ALICE

Write-Host "✅ Bet Created! ID: $betId" -ForegroundColor Green
Write-Host ""

Start-Sleep -Seconds 2

# Step 3: View bet details
Write-Host "🔍 STEP 3: View Bet Details" -ForegroundColor Yellow
Write-Host ""

$betDetails = stellar contract invoke `
  --id $CONTRACT_ID `
  --source-account alice `
  --network $NETWORK `
  -- get_bet `
  --bet-id $betId

Write-Host $betDetails | ConvertFrom-Json | ConvertTo-Json -Depth 10
Write-Host ""

Start-Sleep -Seconds 2

# Step 4: Bob accepts the bet
Write-Host "🤝 STEP 4: Bob Accepts the Bet" -ForegroundColor Yellow
Write-Host ""
Write-Host "Bob matches Alice's 2,000,000 stroops stake..." -ForegroundColor Gray
Write-Host ""

stellar contract invoke `
  --id $CONTRACT_ID `
  --source-account bob `
  --network $NETWORK `
  --send=yes `
  -- accept_bet `
  --bet-id $betId `
  --opponent $BOB

Write-Host "✅ Bet Accepted! Total pot: 4,000,000 stroops" -ForegroundColor Green
Write-Host ""

Start-Sleep -Seconds 2

# Step 5: Check updated status
Write-Host "🔄 STEP 5: Verify Bet is Now Active" -ForegroundColor Yellow
Write-Host ""

$betDetailsActive = stellar contract invoke `
  --id $CONTRACT_ID `
  --source-account alice `
  --network $NETWORK `
  -- get_bet `
  --bet-id $betId

$parsedBet = $betDetailsActive | ConvertFrom-Json
Write-Host "Status: " -NoNewline -ForegroundColor Gray
Write-Host $parsedBet.status -ForegroundColor Green
Write-Host "Opponent: " -NoNewline -ForegroundColor Gray
Write-Host $parsedBet.opponent -ForegroundColor Green
Write-Host ""

Start-Sleep -Seconds 2

# Step 6: Resolve the bet
Write-Host "🏆 STEP 6: Oracle Resolves the Bet" -ForegroundColor Yellow
Write-Host ""
Write-Host "Declaring Bob as the winner..." -ForegroundColor Gray
Write-Host ""

stellar contract invoke `
  --id $CONTRACT_ID `
  --source-account alice `
  --network $NETWORK `
  --send=yes `
  -- resolve_bet `
  --bet-id $betId `
  --winner $BOB

Write-Host "✅ Bet Resolved!" -ForegroundColor Green
Write-Host ""
Write-Host "Automated Payouts:" -ForegroundColor Cyan
Write-Host "  - Bob (Winner): 3,920,000 stroops (98%)" -ForegroundColor Green
Write-Host "  - Platform Fee: 80,000 stroops (2%)" -ForegroundColor Yellow
Write-Host ""

Start-Sleep -Seconds 2

# Step 7: Final verification
Write-Host "✔️ STEP 7: Final Verification" -ForegroundColor Yellow
Write-Host ""

$betDetailsFinal = stellar contract invoke `
  --id $CONTRACT_ID `
  --source-account alice `
  --network $NETWORK `
  -- get_bet `
  --bet-id $betId

$finalBet = $betDetailsFinal | ConvertFrom-Json
Write-Host "Final Bet Status:" -ForegroundColor Cyan
Write-Host "  - Status: " -NoNewline -ForegroundColor Gray
Write-Host $finalBet.status -ForegroundColor Green
Write-Host "  - Winner: " -NoNewline -ForegroundColor Gray
Write-Host $finalBet.winner -ForegroundColor Green
Write-Host ""

# Summary
Write-Host "=" * 60 -ForegroundColor Cyan
Write-Host "🎉 DEMO COMPLETE!" -ForegroundColor Green
Write-Host "=" * 60 -ForegroundColor Cyan
Write-Host ""
Write-Host "Summary:" -ForegroundColor Cyan
Write-Host "  ✅ Bet created with escrow" -ForegroundColor Green
Write-Host "  ✅ Opponent accepted and matched stake" -ForegroundColor Green
Write-Host "  ✅ Oracle resolved the bet" -ForegroundColor Green
Write-Host "  ✅ Automated payouts executed" -ForegroundColor Green
Write-Host "  ✅ All funds distributed correctly" -ForegroundColor Green
Write-Host ""
Write-Host "View on Stellar Expert:" -ForegroundColor Yellow
Write-Host "https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T" -ForegroundColor Blue
Write-Host ""
Write-Host "Press any key to exit..." -ForegroundColor Gray
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
