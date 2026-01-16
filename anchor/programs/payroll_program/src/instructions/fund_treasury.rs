use anchor_lang::prelude::*;
use crate::errors::ErrorCode;
use crate::states::organization::Organization;
use anchor_lang::system_program;

pub fn fund_treasury(ctx: Context<FundTreasury>, amount: u64) -> Result<()> {
 
    require!(
        amount > 0,
        ErrorCode::InvalidAmount
    );
    

    let cpi_accounts = system_program::Transfer {
        from: ctx.accounts.signer.to_account_info(),
        to: ctx.accounts.organization.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts);
    
    system_program::transfer(cpi_ctx, amount)?;
    
    ctx.accounts.organization.treasury += amount;
    
    msg!("Treasury funded successfully");
    Ok(())
}


#[derive(Accounts)]
pub struct FundTreasury<'info> { 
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