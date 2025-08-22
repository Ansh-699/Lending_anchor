use anchor_lang::prelude::*;

declare_id!("7JXTJN5c9Fme7NveWvxwDHcSbpK8PrgxFsGskd73Ly4K");

mod states;

#[program]
pub mod lending {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {
    
}
