use anchor_lang::prelude::*;

pub mod instructions;
use instructions::*;

pub mod errors;
pub mod states;

declare_id!("A9fnM3skS5kbECt2isFV2EGvS4D7hnsMjnqi2YBwaeed");

#[program]
pub mod payroll_program {
    use super::*;

    pub fn create_org(ctx: Context<CreateOrg>, name:String) -> Result<()> {
        instructions::create_org::create_org(ctx, name)
    }

    pub fn add_worker(ctx: Context<AddWorker>, salary: u64) -> Result<()> {
        instructions::add_worker::add_worker(ctx, salary)
    }

    pub fn fund_treasury(ctx: Context<FundTreasury>, amount: u64) -> Result<()> {
        instructions::fund_treasury::fund_treasury(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw::withdraw(ctx, amount)
    }

    pub fn process_payroll<'info>(ctx: Context<'_, '_, 'info, 'info, ProcessPayroll<'info>>, cycle_timestamp: u64) -> Result<()> {
        instructions::process_payroll::process_payroll(ctx, cycle_timestamp)
    }
}