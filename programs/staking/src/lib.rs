use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod staking {
    use super::*;

    /// Initialize a new staking pool
    pub fn initialize_pool(
        ctx: Context<InitializePool>,
        reward_rate: u64,
        lock_period: i64,
    ) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.authority = ctx.accounts.authority.key();
        pool.stake_token_mint = ctx.accounts.stake_token_mint.key();
        pool.reward_token_mint = ctx.accounts.reward_token_mint.key();
        pool.reward_rate = reward_rate;
        pool.lock_period = lock_period;
        pool.total_staked = 0;
        pool.bump = *ctx.bumps.get("pool").unwrap();

        msg!("Staking pool initialized");
        msg!("Reward rate: {} tokens per second", reward_rate);
        msg!("Lock period: {} seconds", lock_period);

        Ok(())
    }

    /// Stake tokens into the pool
    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::InvalidAmount);

        let pool = &mut ctx.accounts.pool;
        let user_stake = &mut ctx.accounts.user_stake;

        // Transfer tokens from user to pool
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.pool_token_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, amount)?;

        // Update user stake info
        let clock = Clock::get()?;
        
        if user_stake.amount == 0 {
            // First time staking
            user_stake.user = ctx.accounts.user.key();
            user_stake.pool = pool.key();
            user_stake.amount = amount;
            user_stake.stake_timestamp = clock.unix_timestamp;
            user_stake.last_claim_timestamp = clock.unix_timestamp;
            user_stake.bump = *ctx.bumps.get("user_stake").unwrap();
        } else {
            // Calculate and store pending rewards before updating stake
            let pending_rewards = calculate_rewards(
                user_stake.amount,
                pool.reward_rate,
                clock.unix_timestamp - user_stake.last_claim_timestamp,
            )?;
            user_stake.pending_rewards += pending_rewards;
            user_stake.amount += amount;
            user_stake.last_claim_timestamp = clock.unix_timestamp;
        }

        pool.total_staked += amount;

        msg!("Staked {} tokens", amount);
        msg!("Total staked: {}", user_stake.amount);

        Ok(())
    }

    /// Unstake tokens from the pool
    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        let pool = &ctx.accounts.pool;
        let user_stake = &mut ctx.accounts.user_stake;

        require!(amount > 0, StakingError::InvalidAmount);
        require!(amount <= user_stake.amount, StakingError::InsufficientStake);

        // Check if lock period has passed
        let clock = Clock::get()?;
        let time_staked = clock.unix_timestamp - user_stake.stake_timestamp;
        require!(
            time_staked >= pool.lock_period,
            StakingError::StillLocked
        );

        // Calculate pending rewards
        let pending_rewards = calculate_rewards(
            user_stake.amount,
            pool.reward_rate,
            clock.unix_timestamp - user_stake.last_claim_timestamp,
        )?;
        user_stake.pending_rewards += pending_rewards;
        user_stake.last_claim_timestamp = clock.unix_timestamp;

        // Transfer staked tokens back to user
        let seeds = &[
            b"pool",
            pool.authority.as_ref(),
            &[pool.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.pool_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.pool.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
        token::transfer(cpi_ctx, amount)?;

        // Update state
        user_stake.amount -= amount;
        ctx.accounts.pool.total_staked -= amount;

        msg!("Unstaked {} tokens", amount);
        msg!("Remaining stake: {}", user_stake.amount);

        Ok(())
    }

    /// Claim accumulated rewards
    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        let pool = &ctx.accounts.pool;
        let user_stake = &mut ctx.accounts.user_stake;

        let clock = Clock::get()?;
        let time_elapsed = clock.unix_timestamp - user_stake.last_claim_timestamp;

        // Calculate total rewards
        let new_rewards = calculate_rewards(
            user_stake.amount,
            pool.reward_rate,
            time_elapsed,
        )?;
        let total_rewards = user_stake.pending_rewards + new_rewards;

        require!(total_rewards > 0, StakingError::NoRewards);

        // Transfer rewards to user
        let seeds = &[
            b"pool",
            pool.authority.as_ref(),
            &[pool.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.reward_token_account.to_account_info(),
            to: ctx.accounts.user_reward_account.to_account_info(),
            authority: ctx.accounts.pool.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
        token::transfer(cpi_ctx, total_rewards)?;

        // Reset pending rewards and update timestamp
        user_stake.pending_rewards = 0;
        user_stake.last_claim_timestamp = clock.unix_timestamp;

        msg!("Claimed {} reward tokens", total_rewards);

        Ok(())
    }
}

// Helper function to calculate rewards
fn calculate_rewards(stake_amount: u64, reward_rate: u64, time_elapsed: i64) -> Result<u64> {
    let rewards = (stake_amount as u128)
        .checked_mul(reward_rate as u128)
        .unwrap()
        .checked_mul(time_elapsed as u128)
        .unwrap()
        .checked_div(1_000_000_000)
        .unwrap() as u64;
    
    Ok(rewards)
}

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + StakingPool::INIT_SPACE,
        seeds = [b"pool", authority.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, StakingPool>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub stake_token_mint: Account<'info, token::Mint>,
    pub reward_token_mint: Account<'info, token::Mint>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(
        mut,
        seeds = [b"pool", pool.authority.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, StakingPool>,
    
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserStake::INIT_SPACE,
        seeds = [b"user_stake", pool.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub user_stake: Account<'info, UserStake>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub pool_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(
        mut,
        seeds = [b"pool", pool.authority.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, StakingPool>,
    
    #[account(
        mut,
        seeds = [b"user_stake", pool.key().as_ref(), user.key().as_ref()],
        bump = user_stake.bump,
        has_one = user
    )]
    pub user_stake: Account<'info, UserStake>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub pool_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(
        seeds = [b"pool", pool.authority.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, StakingPool>,
    
    #[account(
        mut,
        seeds = [b"user_stake", pool.key().as_ref(), user.key().as_ref()],
        bump = user_stake.bump,
        has_one = user
    )]
    pub user_stake: Account<'info, UserStake>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(mut)]
    pub user_reward_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub reward_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct StakingPool {
    pub authority: Pubkey,
    pub stake_token_mint: Pubkey,
    pub reward_token_mint: Pubkey,
    pub reward_rate: u64,
    pub lock_period: i64,
    pub total_staked: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct UserStake {
    pub user: Pubkey,
    pub pool: Pubkey,
    pub amount: u64,
    pub stake_timestamp: i64,
    pub last_claim_timestamp: i64,
    pub pending_rewards: u64,
    pub bump: u8,
}

#[error_code]
pub enum StakingError {
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Insufficient stake")]
    InsufficientStake,
    #[msg("Tokens are still locked")]
    StillLocked,
    #[msg("No rewards to claim")]
    NoRewards,
}
