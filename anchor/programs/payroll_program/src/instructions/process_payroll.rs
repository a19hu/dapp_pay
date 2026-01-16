use anchor_lang::prelude::*;
use crate::errors::ErrorCode;
use crate::states::organization::Organization;
use crate::states::worker::Worker;


pub fn process_payroll<'info>(ctx: Context<'_,'_,'info,'info,ProcessPayroll<'info>>,cycle_timestamp: u64) -> Result<()> {
 
    let num_workers = ctx.accounts.organization.workers_count as usize;

    let num_expected_accounts = num_workers * 2;

    require!(
        ctx.remaining_accounts.len() == num_expected_accounts,
        ErrorCode::InvalidNumberOfAccounts
    );

    let organization_key  = ctx.accounts.organization.key();
    let program_id = *ctx.program_id;
    let mut total_payout = 0u64;


    for i in 0..num_workers {

        let pda_idx = i *2 ;
        let wallet_idx = pda_idx + 1;
        let pad_ai = &ctx.remaining_accounts[pda_idx];
        let wallet_ai = &ctx.remaining_accounts[wallet_idx];

        let worker_wallet_key = wallet_ai.key();
        let worker_pda_seeds = &[
            b"worker".as_ref(),
            organization_key.as_ref(),
            worker_wallet_key.as_ref(),
        ];
        let (expected_worker_pda, _) = Pubkey::find_program_address(worker_pda_seeds, &program_id);

        require_keys_eq!(pad_ai.key(), expected_worker_pda, ErrorCode::InvalidPDA);

        let worker = Account::<Worker>::try_from(&pad_ai)?;

        if worker.last_paid_cycle < cycle_timestamp {

            total_payout = total_payout.checked_add(worker.salary).ok_or(ErrorCode::MathOverflow)?;

        }

        require!(
            ctx.accounts.organization.treasury >= total_payout,
            ErrorCode::InvalidNumberOfAccounts
        );

    }

    for i in 0..num_workers {
        let pda_idx = i * 2;
        let wallet_idx = pda_idx + 1;

        let pda_ai = &ctx.remaining_accounts[pda_idx];
        let wallet_ai = &ctx.remaining_accounts[wallet_idx];

        let mut worker = Account::<Worker>::try_from(pda_ai)?;

        if worker.last_paid_cycle < cycle_timestamp {
            let salary_amount = worker.salary;

            // Update worker data
            worker.last_paid_cycle = cycle_timestamp;

            // Serialize updated worker data
            let mut data = pda_ai.try_borrow_mut_data()?;
            worker.try_serialize(&mut &mut data[..])?;
            drop(data);

            // Transfer lamports directly (not using system_program::transfer)
            // This is necessary because the org PDA contains data
            **ctx
                .accounts
                .organization
                .to_account_info()
                .try_borrow_mut_lamports()? -= salary_amount;
            **wallet_ai.try_borrow_mut_lamports()? += salary_amount;

            // Update treasury
            ctx.accounts.organization.treasury = ctx.accounts.organization.treasury.saturating_sub(salary_amount);
        }
    }

    msg!(
        "Payroll processed for org '{}': {} lamports paid to {} workers",
        ctx.accounts.organization.name,
        total_payout,
        num_workers
    );
    
    Ok(())
}

#[derive(Accounts)]
pub struct ProcessPayroll<'info>{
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