# 🎲 COMPLETE BEGINNER'S GUIDE - Stellar Betting Platform Demo

**Time Required: 10-15 minutes**  
**No prior knowledge needed!**

---

## 📚 What We're Going to Do

You're going to:
1. ✅ View the live smart contract on the blockchain
2. ✅ See what bets already exist
3. ✅ Create your own bet (Alice stakes 2 XLM)
4. ✅ Have someone else join (Bob matches 2 XLM)
5. ✅ Resolve the bet (declare a winner)
6. ✅ Watch automated payouts happen (winner gets 3.92 XLM, platform gets 0.08 XLM)

All on the **real Stellar testnet blockchain**! (Don't worry, it's free test money)

---

## 🎬 PART 1: See What Already Exists (2 minutes)

### Step 1.1: View the Smart Contract
1. **Click this link** (it will open in your browser):
   ```
   https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T
   ```

2. **What you're seeing:**
   - This is YOUR betting platform smart contract
   - It's live on the Stellar testnet blockchain
   - Click the **"Operations"** tab to see past transactions

3. **Cool things to notice:**
   - Contract address: `CCXA35...XU7T` (that's the ID)
   - You can see all transactions that happened
   - It's public - anyone can verify!

---

### Step 1.2: Open PowerShell Terminal
1. Press `Windows Key` + `R`
2. Type: `powershell`
3. Press Enter
4. A blue/black window opens - this is your terminal!

---

### Step 1.3: Check How Many Bets Exist
1. **Copy this entire command** (Ctrl+C):
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet -- get_bet_count
   ```

2. **Paste it in PowerShell** (right-click in the window)

3. **Press Enter**

4. **You should see a number** (probably `2`)
   - This means 2 bets have been created so far!

---

### Step 1.4: List Open Bets
1. **Copy this command:**
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet -- list_open_bets
   ```

2. **Paste and press Enter**

3. **You should see:** `[]` (empty brackets)
   - This means no bets are currently waiting for opponents
   - All existing bets were either resolved or cancelled

---

## 🎯 PART 2: Create Your First Bet! (3 minutes)

**What's about to happen:**
- You (as Alice) will create a bet
- You'll stake 2 million stroops (0.2 XLM - free test money)
- The smart contract will hold your money safely
- You'll be betting on "Demo_Bet"

---

### Step 2.1: Create the Bet
1. **Copy this ENTIRE command** (it's long!):
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- create_bet --creator GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW --amount 2000000 --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC --description Demo_Bet --oracle GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
   ```

2. **Paste in PowerShell and press Enter**

3. **Wait 5-10 seconds...** You'll see:
   - Signing transaction...
   - Transfer event (your money moving to contract)
   - `bet_new` event
   - **A NUMBER at the end** - this is your Bet ID!

4. **IMPORTANT: Write down that number!** Let's say it's `2`

---

### Step 2.2: Verify Your Bet Was Created
1. **Copy this command** (replace `2` with YOUR bet ID):
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet -- get_bet --bet-id 2
   ```

2. **Press Enter**

3. **You'll see JSON data** showing:
   ```json
   {
     "amount": "2000000",
     "creator": "GA7ZLEO3...",
     "description": "Demo_Bet",
     "status": "Open",
     "opponent": null,
     "winner": null
   }
   ```

4. **What this means:**
   - ✅ Your bet exists!
   - ✅ Status is "Open" (waiting for opponent)
   - ✅ Your 2M stroops are in escrow
   - ✅ No opponent yet (`null`)

---

## 🤝 PART 3: Someone Joins Your Bet (3 minutes)

**What's about to happen:**
- Bob (another user) sees your bet
- Bob decides to accept it
- Bob stakes matching 2M stroops
- Total pot is now 4M stroops (0.4 XLM)

---

### Step 3.1: Bob Accepts the Bet
1. **Copy this command** (replace `2` with YOUR bet ID):
   ```powershell
   stellar contract invoke --id betting --source-account bob --network testnet --send=yes -- accept_bet --bet-id 2 --opponent GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B
   ```

2. **Press Enter**

3. **Wait 5-10 seconds...** You'll see:
   - Signing transaction...
   - Transfer event (Bob's money to contract)
   - `bet_join` event
   - ✅ Success!

---

### Step 3.2: Check the Bet Status Changed
1. **Run this again** (replace `2` with your bet ID):
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet -- get_bet --bet-id 2
   ```

2. **Look at the differences:**
   ```json
   {
     "status": "Active",           ← Changed from "Open"!
     "opponent": "GCY7CS76...",    ← Bob is here now!
     "amount": "2000000"
   }
   ```

3. **What happened:**
   - ✅ Status changed: Open → Active
   - ✅ Bob joined as opponent
   - ✅ Contract now holds 4M stroops total
   - ✅ Bet is ready to be resolved!

---

## 🏆 PART 4: Resolve the Bet & See Automated Payouts (3 minutes)

**What's about to happen:**
- You (as the oracle) will declare Bob as the winner
- Smart contract will AUTOMATICALLY:
  - Calculate 98% for winner = 3,920,000 stroops
  - Calculate 2% platform fee = 80,000 stroops
  - Send money instantly!

---

### Step 4.1: Declare Bob as Winner
1. **Copy this command** (replace `2` with your bet ID):
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- resolve_bet --bet-id 2 --winner GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B
   ```

2. **Press Enter**

3. **Watch the magic happen!** You'll see:
   ```
   📅 Transfer: 3,920,000 to Bob (98% of pot)
   📅 Transfer: 80,000 to Admin (2% fee)
   📅 bet_win event emitted
   ```

4. **That's it! The bet is resolved and paid out!**

---

### Step 4.2: Verify Final State
1. **Check the bet one last time:**
   ```powershell
   stellar contract invoke --id betting --source-account alice --network testnet -- get_bet --bet-id 2
   ```

2. **Final status:**
   ```json
   {
     "status": "Resolved",           ← Finished!
     "winner": "GCY7CS76...",        ← Bob won!
     "amount": "2000000"
   }
   ```

---

## 🎉 PART 5: See It On The Blockchain! (2 minutes)

### Step 5.1: View on Stellar Expert
1. **Go back to this URL:**
   ```
   https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T
   ```

2. **Click "Operations" tab**

3. **Refresh the page** (F5)

4. **You'll see your 3 new transactions:**
   - `create_bet` - Alice creates bet
   - `accept_bet` - Bob joins
   - `resolve_bet` - Winner declared & paid

5. **Click on each transaction** to see details!

---

### Step 5.2: See the Events
1. **While on Stellar Expert, click "Events" tab**

2. **You'll see:**
   - `bet_new` event (when you created)
   - `bet_join` event (when Bob accepted)
   - `bet_win` event (when resolved)

---

## 📊 What Just Happened - Full Breakdown

| Step | Who | Action | Money Movement |
|------|-----|--------|----------------|
| 1 | Alice | Created bet | 2M stroops → Contract |
| 2 | Bob | Accepted bet | 2M stroops → Contract |
| 3 | Contract | Total escrow | **4M stroops held** |
| 4 | Oracle | Resolved (Bob wins) | — |
| 5 | Contract | Automated payout | 3.92M → Bob, 80K → Admin |

**Starting balances:**
- Alice: 10M stroops
- Bob: 10M stroops

**Ending balances:**
- Alice: 8M stroops (lost 2M)
- Bob: 11.92M stroops (gained 1.92M net)
- Admin: 80K stroops (platform fee)

**Bob's profit: 1,920,000 stroops (0.192 XLM)**

---

## 🎮 BONUS: Try the Web Interface

### Open the Betting Interface
1. **In PowerShell, type:**
   ```powershell
   cd C:\Stellar\soroban-hello-world\contracts\betting-platform
   Start-Process bet-interface.html
   ```

2. **A webpage opens!**

3. **Try the tabs:**
   - **Create Bet**: Fill in form → generates command for you
   - **Browse Bets**: See open bets
   - **Manage Bets**: Resolve or cancel
   - **How To**: Instructions

4. **Cool feature:** It auto-generates all commands - you just copy/paste!

---

## 🚀 Run Automated Demo (Optional)

Want to see everything happen automatically?

1. **In PowerShell:**
   ```powershell
   cd C:\Stellar\soroban-hello-world\contracts\betting-platform
   .\run-demo.ps1
   ```

2. **Sit back and watch!** The script:
   - Creates a bet
   - Accepts it
   - Resolves it
   - Shows all the payouts
   - All with colorful output!

---

## ❓ Troubleshooting

**"stellar: command not found"**
- Stellar CLI isn't installed or not in PATH
- Solution: Restart PowerShell or reinstall Stellar CLI

**"Account not found"**
- Your testnet account needs XLM
- Solution: Run `stellar keys fund alice --network testnet`

**"Bet ID not found"**
- You used the wrong bet ID
- Solution: Run `get_bet_count` to see total bets, try IDs 0, 1, 2, etc.

**Nothing happens after command**
- Command might be stuck
- Solution: Wait 10 seconds, press Ctrl+C, try again

---

## 🎯 Quick Command Cheat Sheet

```powershell
# See total bets
stellar contract invoke --id betting --source-account alice --network testnet -- get_bet_count

# List open bets
stellar contract invoke --id betting --source-account alice --network testnet -- list_open_bets

# View bet details (replace 2 with bet ID)
stellar contract invoke --id betting --source-account alice --network testnet -- get_bet --bet-id 2

# Create bet
stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- create_bet --creator GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW --amount 2000000 --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC --description Demo_Bet --oracle GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW

# Accept bet (replace 2 with bet ID)
stellar contract invoke --id betting --source-account bob --network testnet --send=yes -- accept_bet --bet-id 2 --opponent GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B

# Resolve bet - Bob wins (replace 2 with bet ID)
stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- resolve_bet --bet-id 2 --winner GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B

# Resolve bet - Alice wins (replace 2 with bet ID)
stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- resolve_bet --bet-id 2 --winner GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
```

---

## 🎊 Congratulations!

You just:
- ✅ Created a bet on the blockchain
- ✅ Had someone join your bet
- ✅ Resolved it with automated payouts
- ✅ Saw everything on Stellar Explorer
- ✅ Understand how P2P betting works!

**This is a REAL smart contract on REAL blockchain!** (testnet, but same tech as mainnet)

---

## 📚 What You Learned

1. **Smart Contracts**: Code that runs on blockchain and can't be stopped
2. **Escrow**: Money held safely until conditions are met
3. **Oracle**: Trusted party that provides real-world information
4. **Automated Execution**: Code runs automatically when conditions are met
5. **Transparent**: Anyone can verify all transactions
6. **Trustless**: No need to trust the other person - code enforces rules

---

## 🔗 Important Links

**Your Contract:**
```
https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T
```

**Documentation:**
- Stellar Developer Docs: https://developers.stellar.org
- Soroban Examples: https://github.com/stellar/soroban-examples

---

**Questions? Just ask! You're now a blockchain betting platform expert! 🚀**
