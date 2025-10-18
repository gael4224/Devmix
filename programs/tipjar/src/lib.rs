
use anchor_lang::prelude::*;

declare_id!("ZHRxYgUT1PR7MJCxh4TF9LgzoopbtcGidE9XiVk6mYU");

#[program]
pub mod tipjar {
    use super::*;

    // Instrucción para enviar una propina
    pub fn send_tip(ctx: Context<SendTip>, name: String, amount: u64) -> Result<()> {
        let tip = &mut ctx.accounts.tip;
        tip.user = ctx.accounts.user.key();
        tip.name = name;
        tip.amount = amount;

        // Transferir SOL del usuario al programa (vault)
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.user.key(),
            &ctx.accounts.vault.key(),
            amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.user.to_account_info(),
                ctx.accounts.vault.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        Ok(())
    }
}

// Definición de cuentas necesarias para ejecutar la instrucción
#[derive(Accounts)]
pub struct SendTip<'info> {
    #[account(init, payer = user, space = 8 + 32 + 4 + 32 + 8)]
    pub tip: Account<'info, Tip>,
    #[account(mut)]
    pub user: Signer<'info>,
    /// CHECK: This is the vault account that will receive the tips
    #[account(mut)]
    pub vault: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}

// Estructura personalizada para la propina
#[account]
pub struct Tip {
    pub user: Pubkey,	// wallet del usuario
    pub name: String,	// nombre del usuario
    pub amount: u64,	// cantidad donada
}