use anchor_lang::prelude::*;
use crate::errors::ErrorCode;
use crate::states::worker::Worker;
use crate::states::organization::Organization;



pub fn add_worker(ctx: Context<AddWorker>, salary: u64) -> Result<()> {
 
    require!(
        salary > 0,
        ErrorCode::InvalidSalaryAmount
    );

    let worker = &mut ctx.accounts.worker;
    let organization = &mut ctx.accounts.organization;

    worker.organization_pubkey = organization.key();
    worker.worker_pubkey = ctx.accounts.worker_pubkey.key();
    worker.name = ctx.accounts.worker_pubkey.key().to_string();
    worker.salary = salary;
    worker.last_paid_cycle = 0;
    worker.created_at = Clock::get().unwrap().unix_timestamp as u64;
    worker.bump = ctx.bumps.worker;

    organization.workers_count += 1;

    msg!("Worker added successfully");
    Ok(())
}




#[derive(Accounts)]
pub struct AddWorker<'info> { 
 
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Worker::INIT_SPACE,
        seeds = [
            b"worker".as_ref(),
            organization.key().as_ref(),
            worker_pubkey.key().as_ref(),
        ],
        bump,
    )]
    pub worker: Account<'info, Worker>,

    /// CHECK: Used for PDA derivation
    pub worker_pubkey: AccountInfo<'info>,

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