use anchor_lang::prelude::*;

declare_id!("5G4bkvjH6EMSYhvUsKEZYRjp8gvqCALSwJP2aWYQgVwo");

#[program]
pub mod data_holder {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let storage = &mut ctx.accounts.storage;
        storage.x = 9;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize <'info> {
    #[account(init, payer = user, space = 8 + Storage::INIT_SPACE , seeds = [], bump)]
    pub storage: Account<'info, Storage>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,

}


#[account]
#[derive(InitSpace)]
pub struct Storage {
    x: u64,
}