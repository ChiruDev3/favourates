use anchor_lang::prelude::*;

declare_id!("7TcPFgmSBJthjnQWChAJXsZhCCeeS4QM4fJv1X75ipq1");

#[program]
pub mod favourates{
    use super::*;

    pub fn set_favourates(ctx:Context<SetFavourates>,number:u64,colour:String,hobbies:String)->Result<()>{
        ctx.accounts.favourates.set_inner(Favourates { number, colour, hobbies });
        Ok(())
    }

    #[derive(Accounts)]
    pub struct SetFavourates<'info>{
        #[account(mut)]
        pub user:Signer<'info>,
        #[account(init,payer = user,space = 8 + Favourates::INIT_SPACE,seeds = [b"favourates", user.key().as_ref()],bump)]
        pub favourates:Account<'info, Favourates>,
        pub system_program:Program<'info,System>,
    }
    #[account]
    #[derive(InitSpace)]
    pub struct Favourates{
        pub number:u64,
        #[max_len(50)]
        pub colour:String,
        #[max_len(50)]
        pub hobbies:String,
    }
}
