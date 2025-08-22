#![cfg_attr(not(test), no_std)]
use instructions::*;
use pinocchio::{
    account_info::AccountInfo, default_allocator, program_entrypoint, program_error::ProgramError,
    pubkey::Pubkey, ProgramResult,
};
use utils::Context;

#[cfg(not(test))]
use pinocchio::nostd_panic_handler;

pub mod constants;
pub mod instructions;
pub mod state;
#[cfg(test)]
pub mod tests;
pub mod token2022;
pub mod utils;

program_entrypoint!(process_instruction);
default_allocator!();

#[cfg(not(test))]
nostd_panic_handler!();

// srsAwVAQxYzsQNTQ2sLwbj7LyVTrvn6JX8pSGzaubFk
pub const ID: Pubkey = [0x0d, 0x07, 0x6c, 0x4a, 0xc1, 0xa4, 0x9a, 0x84, 0x49, 0xef, 0x81, 0xc5, 0x2d, 0x5e, 0x44, 0xe5, 0x61, 0x10, 0xba, 0x4f, 0xbe, 0xf7, 0x50, 0x6b, 0x9f, 0x27, 0xb7, 0x8b, 0x7a, 0xf8, 0xab, 0x2f];

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let (discriminator, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;
    match discriminator {
        0 => CreateClass::process(Context { accounts, data }),
        1 => UpdateClassMetadata::process(Context { accounts, data }),
        2 => FreezeClass::process(Context { accounts, data }),
        3 => CreateRecord::process(Context { accounts, data }),
        4 => UpdateRecord::process(Context { accounts, data }),
        5 => TransferRecord::process(Context { accounts, data }),
        6 => DeleteRecord::process(Context { accounts, data }),
        7 => FreezeRecord::process(Context { accounts, data }),
        8 => MintTokenizedRecord::process(Context { accounts, data }),
        9 => FreezeTokenizedRecord::process(Context { accounts, data }),
        10 => TransferTokenizedRecord::process(Context { accounts, data }),
        11 => BurnTokenizedRecord::process(Context { accounts, data }),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
