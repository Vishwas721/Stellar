# 🎲 Betting Platform - Quick Reference Card

## 📋 Contract Info
```
Address: CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T
Alias: betting
Network: Stellar Testnet
Explorer: https://stellar.expert/explorer/testnet/contract/CCXA35...
```

## ⚡ Quick Commands

### View Stats
```powershell
# Total bets
stellar contract invoke --id betting --source-account alice --network testnet -- get_bet_count

# Open bets
stellar contract invoke --id betting --source-account alice --network testnet -- list_open_bets

# Bet details
stellar contract invoke --id betting --source-account alice --network testnet -- get_bet --bet-id 0
```

### Create Bet (1-liner)
```powershell
stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- create_bet --creator GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW --amount 1000000 --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC --description Test --oracle GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
```

### Accept Bet (1-liner)
```powershell
stellar contract invoke --id betting --source-account bob --network testnet --send=yes -- accept_bet --bet-id 0 --opponent GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B
```

### Resolve Bet (1-liner)
```powershell
stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- resolve_bet --bet-id 0 --winner GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B
```

### Cancel Bet (1-liner)
```powershell
stellar contract invoke --id betting --source-account alice --network testnet --send=yes -- cancel_bet --bet-id 0
```

## 💰 Fee Calculator

| Pot Size | Winner Gets (98%) | Platform Fee (2%) |
|----------|-------------------|-------------------|
| 1 XLM    | 0.98 XLM          | 0.02 XLM          |
| 10 XLM   | 9.8 XLM           | 0.2 XLM           |
| 100 XLM  | 98 XLM            | 2 XLM             |

## 🎯 Demo Script (30 seconds)

1. **Show contract** on Stellar Expert (5s)
2. **Create bet** - Run create command (10s)
3. **Accept bet** - Run accept command (10s)
4. **Resolve** - Show automated payout (5s)

## 📱 Share Links

**Contract Explorer:**
```
https://stellar.expert/explorer/testnet/contract/CCXA35OLTO5NPF3ATU4QU5S7N74UQ4PCHV53NVMAIBZY43DSVO7YXU7T
```

**Demo Page:**
```
file:///C:/Stellar/soroban-hello-world/contracts/betting-platform/demo.html
```

**GitHub (if published):**
```
https://github.com/<YOUR_USERNAME>/stellar-betting-platform
```

## 🎬 Run Automated Demo

```powershell
cd C:\Stellar\soroban-hello-world\contracts\betting-platform
.\run-demo.ps1
```

## 🔑 Key Accounts

```
Alice: GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
Bob:   GCY7CS763E2XMRKEVJ2SJVQ3AWN3NBN4R2MYMR2HKZZUAHXJUXNA2Y5B
Token: CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC (XLM)
```

## ✅ Pre-Demo Checklist

- [ ] Contract deployed and accessible
- [ ] Testnet accounts funded
- [ ] Demo script tested
- [ ] Browser open to Stellar Expert
- [ ] Terminal ready
- [ ] Screen recording started (optional)

## 💡 Talking Points

**30-second pitch:**
"Peer-to-peer betting on Stellar. Smart contract holds both stakes. Oracle declares winner. Instant automated payout. 2% fee. Completely trustless."

**Technical highlights:**
- Built with Rust + Soroban
- Automated escrow system
- Oracle-based resolution
- Event emissions for indexing
- 7/7 tests passing

## 🐛 Troubleshooting

**Error: Command not found**
```powershell
# Check Stellar CLI
stellar --version
```

**Error: Account not found**
```powershell
# Fund account
stellar keys fund alice --network testnet
```

**Error: Insufficient balance**
```powershell
# Check balance
stellar contract invoke --id CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC --source-account alice --network testnet -- balance --id GA7ZLEO3LRVFQYWCGS65DNZNCC4HA3ZRUSR2HKBARWGJDPLTVBDEO5LW
```

## 📊 Live Stats (as of last run)

```
Total Bets:    2
Open Bets:     0
Resolved:      1
Cancelled:     1
Total Volume:  3,000,000 stroops (0.3 XLM)
```

---

**Quick Start:** Run `.\run-demo.ps1` or open `demo.html` in browser!
