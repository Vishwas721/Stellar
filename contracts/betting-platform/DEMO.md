# 🎲 Live Demo: P2P Betting Platform

## 🌐 Live Contract on Testnet

**Contract Address**: `CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T`  
**Explorer**: https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T  
**Alias**: `betting`

---

## 🚀 Quick Demo Script (Copy-Paste Ready)

### Step 1: View Current State

```powershell
# Check total bets created
stellar contract invoke --id betting --source-account alice --network testnet -- get_bet_count

# List all open bets
stellar contract invoke --id betting --source-account alice --network testnet -- list_open_bets
```

---

### Step 2: Create a New Bet

```powershell
# Alice creates a bet: "Warriors win tonight" for 1 XLM (10,000,000 stroops)
stellar contract invoke `
  --id betting `
  --source-account alice `
  --network testnet `
  --send=yes `
  -- create_bet `
  --creator GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW `
  --amount 10000000 `
  --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC `
  --description Warriors `
  --oracle GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
```

**Expected Output:**
```
📅 Transfer event: 10,000,000 stroops to contract (ESCROW)
📅 bet_new event emitted
Returns: <BET_ID>
```

---

### Step 3: View Bet Details

```powershell
# Replace <BET_ID> with the returned ID (e.g., 0)
stellar contract invoke `
  --id betting `
  --source-account alice `
  --network testnet `
  -- get_bet `
  --bet-id <BET_ID>
```

**Expected Output:**
```json
{
  "id": 0,
  "creator": "GA7ZLEO3...",
  "opponent": null,
  "amount": "10000000",
  "token": "CDLZFC3S...",
  "description": "Warriors",
  "oracle": "GA7ZLEO3...",
  "status": "Open",
  "winner": null,
  "created_at": 1763023910
}
```

---

### Step 4: Someone Accepts the Bet

```powershell
# Bob accepts the bet (matching the 10M stroops stake)
stellar contract invoke `
  --id betting `
  --source-account bob `
  --network testnet `
  --send=yes `
  -- accept_bet `
  --bet-id <BET_ID> `
  --opponent GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B
```

**Expected Output:**
```
📅 Transfer event: 10,000,000 stroops from Bob to contract
📅 bet_join event emitted
Status changed: Open → Active
Total pot in escrow: 20,000,000 stroops (2 XLM)
```

---

### Step 5: Oracle Resolves the Bet

```powershell
# Oracle declares the winner (e.g., Alice wins)
stellar contract invoke `
  --id betting `
  --source-account alice `
  --network testnet `
  --send=yes `
  -- resolve_bet `
  --bet-id <BET_ID> `
  --winner GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
```

**Expected Output:**
```
📅 Transfer: 19,600,000 stroops to Alice (98% of pot)
📅 Transfer: 400,000 stroops to Admin (2% platform fee)
📅 bet_win event emitted
Status changed: Active → Resolved
Contract balance: 0 (all funds distributed)
```

---

### Step 6: Verify Final State

```powershell
# Check the resolved bet
stellar contract invoke `
  --id betting `
  --source-account alice `
  --network testnet `
  -- get_bet `
  --bet-id <BET_ID>
```

**Expected Output:**
```json
{
  "id": 0,
  "status": "Resolved",
  "winner": "GA7ZLEO3...",
  "opponent": "GCY7CS76...",
  ...
}
```

---

## 📸 Visual Proof Points

### 1. Stellar Expert Explorer
Show the contract on Stellar Expert:
- Navigate to: https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T
- Show **Operations** tab for transaction history
- Show **Events** tab for bet_new, bet_join, bet_win events

### 2. Transaction Receipts
Each operation generates a transaction hash. Share these links:
```
Create Bet: https://stellar.expert/explorer/testnet/tx/<TX_HASH>
Accept Bet: https://stellar.expert/explorer/testnet/tx/<TX_HASH>
Resolve Bet: https://stellar.expert/explorer/testnet/tx/<TX_HASH>
```

### 3. Balance Changes
Show balance history of participants:
```powershell
# Check Alice's balance history
stellar contract invoke `
  --id CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC `
  --source-account alice `
  --network testnet `
  -- balance `
  --id GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
```

---

## 🎬 Live Demo Flow (For Presentations)

### Option A: Screen Recording Script

1. **Open Terminal** (split screen with Explorer)
2. **Run**: `stellar contract invoke --id betting --network testnet -- get_bet_count`
3. **Show**: Current state (number of bets)
4. **Run**: Create bet command
5. **Show**: Stellar Expert transaction immediately
6. **Switch to Bob's account**, accept bet
7. **Show**: Both transfer events in Explorer
8. **Resolve bet**, show automated payouts
9. **Verify**: Final balances

### Option B: Video Walkthrough

Record a 2-minute video showing:
1. Contract on Stellar Expert (0:00-0:15)
2. Creating a bet in terminal (0:15-0:30)
3. Accepting bet (0:30-0:45)
4. Resolving bet with payouts (0:45-1:15)
5. Final verification & recap (1:15-2:00)

---

## 🧪 Test Scenarios for Demo

### Scenario 1: Sports Bet
```
Description: "Lakers_Win"
Amount: 5 XLM
Participants: Alice vs Bob
Winner: Bob
Expected: Bob gets 9.8 XLM, Platform gets 0.2 XLM
```

### Scenario 2: Gaming Tournament
```
Description: "CSGO_TeamA"
Amount: 2 XLM
Participants: Charlie vs Dave
Winner: Charlie
Expected: Charlie gets 3.92 XLM, Platform gets 0.08 XLM
```

### Scenario 3: Cancelled Bet
```
Description: "Test_Only"
Amount: 1 XLM
Action: Creator cancels before anyone accepts
Expected: Full 1 XLM refund to creator
```

---

## 📊 Key Metrics to Highlight

| Metric | Value |
|--------|-------|
| **Total Bets Created** | Run `get_bet_count()` |
| **Active Bets** | Run `list_open_bets().length` |
| **Platform Fee** | 2% (hardcoded) |
| **Escrow Security** | 100% (all funds locked) |
| **Resolution Time** | Instant (on oracle decision) |
| **Transaction Speed** | ~5 seconds per operation |

---

## 🎯 Demo Talking Points

### For Non-Technical Audience
1. "This is a trustless betting platform - no one can steal your money"
2. "Smart contract acts as an automated escrow agent"
3. "When you win, you get paid instantly - no waiting for withdrawals"
4. "2% platform fee is much lower than traditional betting platforms"
5. "All transactions are transparent on the blockchain"

### For Technical Audience
1. "Built on Stellar's Soroban smart contracts in Rust"
2. "Automated escrow with atomic settlement"
3. "Oracle-based resolution pattern for real-world events"
4. "Event emissions for off-chain indexing"
5. "Gas-efficient storage with persistent and instance storage"
6. "Comprehensive test coverage with 7 passing unit tests"

---

## 🔗 Share These Links

**Contract Explorer**:  
https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T

**Source Code**:  
`C:\Stellar\soroban-hello-world\contracts\betting-platform\contracts\hello-world\src\lib.rs`

**Documentation**:  
`C:\Stellar\soroban-hello-world\contracts\betting-platform\README.md`

---

## 🎥 Create a Quick Demo Video

### Using OBS or Screen Recorder

1. **Title Slide** (5 sec): "P2P Betting Platform on Stellar"
2. **Explorer View** (15 sec): Show contract on Stellar Expert
3. **Create Bet** (20 sec): Terminal command + transaction confirmation
4. **Accept Bet** (20 sec): Second user joins
5. **Resolve** (30 sec): Show automated payouts with balance changes
6. **Summary** (10 sec): Key features recap

**Total Runtime**: ~90 seconds

---

## 📱 Social Media Posts

### Twitter/X
```
Just deployed a P2P betting platform on @StellarOrg! 🎲

✅ Automated escrow
✅ Instant payouts
✅ Oracle-based resolution
✅ 2% platform fee

Live on testnet: https://stellar.expert/explorer/testnet/contract/CCXA35...

Built with #Soroban smart contracts 🚀
```

### LinkedIn
```
Excited to share my latest project: A decentralized betting platform on Stellar!

Key features:
• Trustless escrow system
• Automated payouts (98% to winner, 2% platform fee)
• Oracle-based bet resolution
• Full transparency via blockchain

Built with Soroban smart contracts in Rust. All 7 unit tests passing ✅

Check it out: [Link to Explorer]
```

---

## 💻 Create a Simple Web UI (Optional)

### Quick HTML Demo Page

```html
<!DOCTYPE html>
<html>
<head>
    <title>Stellar Betting Platform Demo</title>
    <style>
        body { font-family: Arial; max-width: 800px; margin: 50px auto; }
        .bet-card { border: 2px solid #0088cc; padding: 20px; margin: 20px 0; }
        .status { font-weight: bold; color: #00cc00; }
    </style>
</head>
<body>
    <h1>🎲 P2P Betting Platform Demo</h1>
    
    <div class="bet-card">
        <h3>Live Contract</h3>
        <p>Address: <code>CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T</code></p>
        <a href="https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T" target="_blank">
            View on Stellar Expert →
        </a>
    </div>
    
    <div class="bet-card">
        <h3>Example Bet #0</h3>
        <p><strong>Description:</strong> Lakers_Win</p>
        <p><strong>Amount:</strong> 1,000,000 stroops (0.1 XLM) each</p>
        <p><strong>Status:</strong> <span class="status">Resolved</span></p>
        <p><strong>Winner:</strong> Bob</p>
        <p><strong>Payout:</strong> 1,960,000 stroops (98%)</p>
        <p><strong>Platform Fee:</strong> 40,000 stroops (2%)</p>
    </div>
    
    <h2>How It Works</h2>
    <ol>
        <li>Alice creates a bet and stakes XLM → Funds escrowed</li>
        <li>Bob accepts and matches the stake → Both funds locked</li>
        <li>Oracle resolves the bet → Automated payout to winner</li>
        <li>Winner receives 98% of pot, 2% goes to platform</li>
    </ol>
</body>
</html>
```

Save as `demo.html` and open in browser for a simple presentation page.

---

## ✅ Verification Checklist

Before your demo, verify:

- [ ] Contract is deployed and accessible
- [ ] You have testnet accounts with XLM balance
- [ ] You can create a bet successfully
- [ ] You can accept a bet with a second account
- [ ] You can resolve a bet and see payouts
- [ ] Stellar Expert shows all transactions
- [ ] Screenshots/screen recording ready
- [ ] Demo script practiced at least once

---

## 🎤 Elevator Pitch (30 seconds)

"This is a peer-to-peer betting platform on Stellar blockchain. When two people bet on an outcome, the smart contract holds both stakes in escrow. When an oracle declares the winner, payouts happen automatically - 98% to the winner, 2% platform fee. No middleman, no trust needed, completely transparent. It's like Venmo meets Betfair, but on the blockchain."

---

**Ready to demo!** 🚀 Pick your favorite approach and show the world!
