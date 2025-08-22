use anchor_lang::prelude::*;


#[derive(InitSpace)]
#[account]
pub struct State {
	pub owner: Pubkey,
    pub deposited_sol : u64,
}
