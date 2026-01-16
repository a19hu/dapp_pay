use anchor_lang::prelude::*;
use crate::errors::ErrorCode;
use crate::states::organization::Organization;


pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    
    require!(
        amount > 0,
        ErrorCode::InvalidAmount
    );
    
    require!(
        ctx.accounts.organization.treasury >= amount,
        ErrorCode::InsufficientFunds
    );

    **ctx.accounts.organization.to_account_info().try_borrow_mut_lamports()? -= amount;

    **ctx.accounts.signer.to_account_info().try_borrow_mut_lamports()? += amount;

    ctx.accounts.organization.treasury -= amount;
    
    msg!("Withdrawal successful");
    Ok(())
}


#[derive(Accounts)]
pub struct Withdraw<'info> { 
    #[account(mut)]
    pub signer: Signer<'info>,
    
    #[account(
        mut,
        constraint = organization.authority == signer.key() @ ErrorCode::Unauthorized,
        seeds = [
            b"organization".as_ref(),
            signer.key().as_ref(),
            organization.name.as_bytes(),
        ],
        bump = organization.bump,
    )]
    pub organization: Account<'info, Organization>,


    pub system_program: Program<'info, System>,
}
 