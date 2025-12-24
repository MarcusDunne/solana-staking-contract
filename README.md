# Solana Token Staking Program

A demonstration Solana smart contract showcasing token staking functionality with rewards distribution.

## Description

This Anchor program demonstrates professional Solana blockchain development including:

- SPL token staking mechanics
- Time-based reward calculation
- Lock period enforcement
- PDA (Program Derived Address) management
- Cross-Program Invocation (CPI)
- Secure state management

## Features

- ✅ Stake SPL tokens into a pool
- ✅ Earn rewards over time
- ✅ Configurable reward rates
- ✅ Customizable lock periods
- ✅ Claim accumulated rewards
- ✅ Unstake tokens after lock period
- ✅ Multiple user support
- ✅ Secure PDA-based architecture

## Program Architecture

### Accounts

**StakingPool**
- Authority management
- Token mint references
- Reward rate configuration
- Lock period settings
- Total staked tracking

**UserStake**
- Individual stake amounts
- Timestamp tracking
- Pending rewards
- User-pool association

### Instructions

1. **initialize_pool** - Create a new staking pool
2. **stake** - Deposit tokens into the pool
3. **unstake** - Withdraw tokens (after lock period)
4. **claim_rewards** - Claim accumulated rewards

## Technical Highlights

### Blockchain Best Practices
- PDA-based account derivation
- Secure seed management
- Overflow-safe arithmetic
- Time-based calculations
- Token transfer via CPI

### Security Features
- Authority checks
- Lock period enforcement
- Amount validation
- Bump seed verification
- Error handling

### Solana Optimizations
- Efficient account sizing
- Minimal compute units
- Optimized instruction data
- Space-efficient state storage

## Building

```bash
# Install dependencies
npm install

# Build the program
anchor build

# Run tests
anchor test

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

## Usage Example

```typescript
// Initialize staking pool
await program.methods
  .initializePool(
    new BN(1000), // reward rate per second
    new BN(86400) // 24 hour lock period
  )
  .accounts({
    pool,
    authority: wallet.publicKey,
    stakeTokenMint,
    rewardTokenMint,
  })
  .rpc();

// Stake tokens
await program.methods
  .stake(new BN(1000000)) // 1 token (6 decimals)
  .accounts({
    pool,
    userStake,
    user: wallet.publicKey,
    userTokenAccount,
    poolTokenAccount,
  })
  .rpc();

// Claim rewards
await program.methods
  .claimRewards()
  .accounts({
    pool,
    userStake,
    user: wallet.publicKey,
    userRewardAccount,
    rewardTokenAccount,
  })
  .rpc();
```

## Requirements

- Rust 1.70+
- Solana CLI 1.17+
- Anchor Framework 0.29+
- Node.js 16+

## Testing

The program includes comprehensive tests for:
- Pool initialization
- Staking functionality
- Reward calculations
- Unstaking with lock period
- Reward distribution

## Demo Purpose

This is a portfolio demonstration project showing:
- Solana smart contract development
- Anchor framework expertise
- DeFi protocol implementation
- Blockchain security practices

**Note:** This is for demonstration purposes. For production use, conduct thorough security audits.

## Program ID

- **Devnet:** `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS`

## Developer

**Marcus Dunne**
- GitHub: [@MarcusDunne](https://github.com/MarcusDunne)
- Specializing in Solana blockchain and DeFi development

## License

MIT

## Resources

- [Solana Documentation](https://docs.solana.com/)
- [Anchor Framework](https://www.anchor-lang.com/)
- [SPL Token Program](https://spl.solana.com/token)
