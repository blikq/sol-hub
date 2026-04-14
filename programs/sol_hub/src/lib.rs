use anchor_lang::prelude::*;

declare_id!("3GGvwMi2KYx4PLE8TGYQj868cLV4XeD5EPQZaM6roTpL");

#[program]
pub mod sol_hub {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
