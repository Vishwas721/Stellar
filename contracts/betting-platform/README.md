# 🎲 Peer-to-Peer Betting Platform on Stellar

A decentralized, trustless betting platform built on Stellar's Soroban smart contracts with automated escrow and payouts.

## � User Interface

**🚀 [Open Betting Interface](bet-interface.html)** - Create bets, join existing bets, and manage your positions!

The interface provides:
- ✅ Easy bet creation with form validation
- ✅ Browse and join open bets
- ✅ Manage and resolve your bets
- ✅ Auto-generated terminal commands
- ✅ One-click copy to clipboard

Simply open `bet-interface.html` in your browser and follow the wizard!

## �🌟 Features

- **Peer-to-Peer Betting**: Direct betting between two parties without intermediaries
- **Automated Escrow**: Smart contract holds funds securely until bet resolution
- **Oracle-Based Resolution**: Designated oracle resolves bets and triggers automatic payouts
- **Multi-Token Support**: Bet with any Stellar asset (XLM, USDC, custom tokens)
- **Platform Fee**: Sustainable 2% fee on winning payouts
- **Event Emissions**: Track bet lifecycle with on-chain events
- **Cancellation Support**: Creators can cancel unmatched bets with full refunds

## 📋 Contract Functions

### Core Operations

1. **`initialize(admin: Address)`** - One-time setup to configure contract admin
2. **`create_bet(creator, amount, token, description, oracle) -> u64`** - Create new bet with escrow
3. **`accept_bet(bet_id, opponent)`** - Join an open bet as opposing side
4. **`resolve_bet(bet_id, winner)`** - Oracle declares winner and triggers payout
5. **`cancel_bet(bet_id)`** - Creator cancels unmatched bet with full refund

### Query Functions

6. **`get_bet(bet_id) -> Bet`** - Retrieve complete bet details
7. **`get_bet_count() -> u64`** - Total number of bets created
8. **`list_open_bets() -> Vec<u64>`** - Returns IDs of all open bets

## 🏗️ Bet States

```
Open ──────► Active ──────► Resolved
  │                            ↑
  └──► Cancelled              Winner gets 98% of pot
        (refund)               Admin gets 2% fee
```

## 🚀 Quick Start

### Build the Contract

```powershell
stellar contract build
```

**Output**: `target\wasm32v1-none\release\betting_platform.wasm`  
**Hash**: `23ebe13e0ca64d4ccb1141fe9f6c1bb92f83f390b37a02c9d739c3dd00ea8a90`

### Run Tests

```powershell
cd contracts\hello-world
cargo test
```

**Result**: ✅ All 7 tests pass

### Deploy to Testnet

```powershell
# Upload and deploy
stellar contract deploy `
  --wasm target\wasm32v1-none\release\betting_platform.wasm `
  --source-account alice `
  --network testnet `
  --alias betting

# Initialize
stellar contract invoke `
  --id betting `
  --source-account alice `
  --network testnet `
  -- initialize `
  --admin <ADMIN_ADDRESS>
```

## 💡 Usage Examples

### Create a Sports Bet

```powershell
stellar contract invoke `
  --id betting `
  --source-account alice `
  --network testnet `
  -- create_bet `
  --creator <ALICE_ADDRESS> `
  --amount 10000000 `
  --token <USDC_TOKEN_ADDRESS> `
  --description "Lakers_Win" `
  --oracle <ORACLE_ADDRESS>
```

### Accept a Bet

```powershell
stellar contract invoke `
  --id betting `
  --source-account bob `
  --network testnet `
  -- accept_bet `
  --bet-id 0 `
  --opponent <BOB_ADDRESS>
```

### Resolve Bet (Oracle)

```powershell
stellar contract invoke `
  --id betting `
  --source-account oracle `
  --network testnet `
  -- resolve_bet `
  --bet-id 0 `
  --winner <WINNER_ADDRESS>
```

## 📊 Fee Structure

- **Platform Fee**: 2% of total pot
- **Winner Payout**: 98% of total pot
- **Example**: 1000 + 1000 = 2000 → Winner gets 1960, Platform gets 40

## 🔐 Security Features

1. **Authentication**: All operations require proper authorization
2. **Escrow**: Funds locked in contract until resolution
3. **Oracle Control**: Only designated oracle can resolve
4. **Self-Betting Prevention**: Cannot bet against yourself
5. **State Validation**: Strict bet status checks

## 🧪 Test Coverage

```
✅ test_initialize               ✅ test_accept_bet
✅ test_create_bet               ✅ test_cancel_bet
✅ test_resolve_bet_creator_wins ✅ test_list_open_bets
✅ test_resolve_bet_opponent_wins
```

## 📦 Contract Details

- **Name**: `betting-platform`
- **Version**: `0.1.0`
- **SDK**: Soroban SDK v23.1.0
- **Exported Functions**: 8 (initialize, create_bet, accept_bet, resolve_bet, cancel_bet, get_bet, get_bet_count, list_open_bets)

## 🎯 Use Cases

- Sports betting with friends
- Prediction markets
- Gaming tournaments
- Peer challenges
- Decentralized gambling

## 🔄 Event Emissions

- `bet_new` - New bet created
- `bet_join` - Opponent accepts bet
- `bet_win` - Bet resolved with winner
- `bet_void` - Bet cancelled

## 🔗 Resources

- [Stellar Documentation](https://developers.stellar.org/)
- [Soroban Examples](https://github.com/stellar/soroban-examples)

---

**Built with ❤️ on Stellar Soroban**
- Frontend libraries can be added to the top-level directory as well. If you initialized this project with a frontend template via `--frontend-template` you will have those files already included.