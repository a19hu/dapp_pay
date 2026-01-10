use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Worker {
    
    pub organization_pubkey: Pubkey,

    pub worker_pubkey: Pubkey,
    
    #[max_len= 10]
    pub name: String,
    
    pub salary: u64,

    pub last_paid_cycle: u64,

    pub created_at: u64,

    pub bump: u8,
}