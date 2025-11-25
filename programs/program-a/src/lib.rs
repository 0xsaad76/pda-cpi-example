use anchor_lang::prelude::*;
use program_b::program::ProgramB;

declare_id!("FYbJosdKERJPYXG2QMu1vCsHx9dTLWQnuFwjCyEp4A8J");

#[program]
pub mod pda_cpi_example {
    use anchor_lang::prelude::program::invoke_signed;

    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Hello from Program A: {:?}", ctx.program_id);

        let bump = ctx.bumps.pda_account;
        let signer = ctx.accounts.signer.key();

        let instruction = &system_instruction::transfer(
            &ctx.accounts.pda_account.key(),
            &ctx.accounts.signer.key(),
            100_000_000_000
        );

        let accounts_infos = [
            ctx.accounts.pda_account.to_account_info(),
            ctx.accounts.signer.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ];

        let signer_seed: &[&[&[u8]]] = &[&[b"secret", signer.as_ref(), &[bump]]];

        invoke_signed(instruction, &accounts_infos, signer_seed)?;

        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.program_b.to_account_info(),
            program_b::cpi::accounts::Initialize {
                pda_account: ctx.accounts.pda_account.to_account_info(),
            },
            signer_seed
        );

        program_b::cpi::initialize(cpi_context)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// CHECK added AccountInfo for the testing purposes

    #[account(
    mut, 
    seeds= [b"secret", signer.key().as_ref()], 
    bump)]
    pub pda_account: AccountInfo<'info>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub program_b: Program<'info, ProgramB>,
}
