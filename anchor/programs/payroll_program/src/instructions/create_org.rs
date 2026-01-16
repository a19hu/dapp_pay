use anchor_lang::prelude::*;
use crate::errors::ErrorCode;
use crate::states::organization::Organization;


pub fn create_org(ctx: Context<CreateOrg>, name:String) -> Result<()> {
    
    require!(
        name.len() <= 100,
        ErrorCode::InvalidOrgNameLength
    );
    
    let organization = &mut ctx.accounts.organization;

    organization.authority = ctx.accounts.signer.key();
    organization.name = name;
    organization.treasury = 0;
    organization.workers_count = 0;
    organization.created_at = Clock::get().unwrap().unix_timestamp as u64;
    organization.bump = ctx.bumps.organization;


    msg!("Organization created successfully");
    Ok(())
}




#[derive(Accounts)]
#[instruction(name: String)]
pub struct CreateOrg<'info> {
 
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Organization::INIT_SPACE,
        seeds = [
            b"organization".as_ref(),
            signer.key().as_ref(),
            name.as_bytes(),
        ],
        bump,
    )]
    pub organization: Account<'info, Organization>,

    pub system_program: Program<'info, System>,
}