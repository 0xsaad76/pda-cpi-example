use anchor_lang::prelude::*;

declare_id!("6pp9pivpsWDEQDBa6v5vt2pbvPaDRML7BnVdLuuJZFES");

#[program]
pub mod program_b {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        msg!("Hello from Program B");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    // #[account(mut)]
    // signer: Signer<'info>,
    // #[account(init, payer = signer, space = 8 + 8)]
    pub pda_account: Signer<'info>,
}

// pub struct PdaAccount {
//     value: u32,
// }
