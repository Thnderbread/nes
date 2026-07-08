use core::panic;
use std::ops::{BitAnd, BitAndAssign, ShlAssign};

use crate::emulator::opcodes::{AddressMode, Instruction, OPCODES, OpCode};

/// # Status Register (P) https://www.nesdev.org/wiki/Status_flags
///
///  7 6 5 4 3 2 1 0
///  N V _ B D I Z C
///  | |   | | | | +--- Carry Flag
///  | |   | | | +----- Zero Flag
///  | |   | | +------- Interrupt Disable
///  | |   | +--------- Decimal Mode (not used on NES)
///  | |   +----------- Break Command
///  | +--------------- Overflow Flag
///  +----------------- Negative Flag
///
#[allow(
    clippy::empty_line_after_doc_comments,
    clippy::upper_case_acronyms,
    unused
)]
pub enum FLAG {
    Carry,
    Zero,
    Interrupt,
    Decimal,
    Break,
    Overflow,
    Negative,
}

impl FLAG {
    pub fn flag(&self) -> u8 {
        match self {
            FLAG::Carry => 0b0000_0001,
            FLAG::Zero => 0b0000_0010,
            FLAG::Interrupt => 0b0000_0100,
            FLAG::Decimal => 0b0000_1000,
            FLAG::Break => 0b0001_0000,
            FLAG::Overflow => 0b0100_0000,
            FLAG::Negative => 0b1000_0000,
        }
    }
}

const MEMORY_SIZE: usize = 0xFFFF;
const PRG_ROM_START_ADDR: usize = 0x8000;

#[allow(dead_code)]
pub struct Cpu {
    pc: u16,
    stack_pointer: u8,
    regi_a: u8,
    regi_x: u8,
    regi_y: u8,
    regi_status: u8,
    memory: [u8; MEMORY_SIZE],
}

#[allow(dead_code)]
impl Cpu {
    pub fn new() -> Self {
        Self {
            pc: 0,
            stack_pointer: 0,
            regi_a: 0,
            regi_x: 0,
            regi_y: 0,
            regi_status: 0,
            memory: [0; MEMORY_SIZE],
        }
    }

    pub fn load(&mut self, program: Vec<u8>) {
        let prg_end_idx = PRG_ROM_START_ADDR + program.len();
        self.memory[PRG_ROM_START_ADDR..prg_end_idx].copy_from_slice(&program);
        self.pc = PRG_ROM_START_ADDR as u16;
    }

    pub fn run(&mut self) {
        loop {
            match self.fetch_next_op() {
                Some(op) => {
                    self.increment_pc(None);
                    if op.hexcode == 0x00 {
                        break;
                    }
                    let increment_amount = self.dex(op);
                    self.increment_pc(increment_amount);
                }
                None => {
                    let unknown_op = self.memory[self.pc as usize];
                    let idx = self.pc;
                    panic!(
                        "Unknown opcode '{unknown_op}' (hex: {unknown_op:x?}) encountered at index '{idx}' (hex: {idx:x})!"
                    )
                }
            };
        }
    }

    /** Increment PC by `amount`, or by 1 if `amount` is `None`. */
    fn increment_pc(&mut self, amount: Option<u16>) {
        self.pc += amount.unwrap_or(1);
    }

    /** Fetch next opcode */
    fn fetch_next_op(&self) -> Option<&'static OpCode> {
        let op = self.memory[self.pc as usize];

        OPCODES.get(&op)
    }

    /** Decodes and executes `op`. Returns an amount by which to
        increment `PC`.
    */
    fn dex(&mut self, opcode: &OpCode) -> Option<u16> {
        match opcode.instruction_name {
            Instruction::ADC => self.adc(&opcode.address_mode),
            Instruction::AND => self.and(&opcode.address_mode),
            Instruction::ASL => self.asl(&opcode.address_mode),
            Instruction::ASL_A => self.asl_acc(),
            Instruction::BCC => self.bcc(&opcode.address_mode),
            Instruction::BCS => self.bcs(&opcode.address_mode),
            Instruction::BEQ => todo!(),
            Instruction::BIT => todo!(),
            Instruction::BMI => todo!(),
            Instruction::BNE => todo!(),
            Instruction::BPL => todo!(),
            Instruction::BRK => todo!(),
            Instruction::BVC => todo!(),
            Instruction::BVS => todo!(),
            Instruction::CLC => todo!(),
            Instruction::CLD => todo!(),
            Instruction::CLI => todo!(),
            Instruction::CLV => todo!(),
            Instruction::CMP => todo!(),
            Instruction::CPX => todo!(),
            Instruction::CPY => todo!(),
            Instruction::DEC => todo!(),
            Instruction::DEX => todo!(),
            Instruction::DEY => todo!(),
            Instruction::EOR => todo!(),
            Instruction::INC => todo!(),
            Instruction::INX => todo!(),
            Instruction::INY => todo!(),
            Instruction::JMP => todo!(),
            Instruction::JSR => todo!(),
            Instruction::LDA => self.lda(&opcode.address_mode),
            Instruction::LDX => todo!(),
            Instruction::LDY => todo!(),
            Instruction::LSR => todo!(),
            Instruction::NOP => todo!(),
            Instruction::ORA => todo!(),
            Instruction::PHA => todo!(),
            Instruction::PHP => todo!(),
            Instruction::PLA => todo!(),
            Instruction::PLP => todo!(),
            Instruction::ROL => todo!(),
            Instruction::ROR => todo!(),
            Instruction::RTI => todo!(),
            Instruction::RTS => todo!(),
            Instruction::SBC => todo!(),
            Instruction::SEC => todo!(),
            Instruction::SED => todo!(),
            Instruction::SEI => todo!(),
            Instruction::STA => todo!(),
            Instruction::STX => todo!(),
            Instruction::STY => todo!(),
            Instruction::TAX => todo!(),
            Instruction::TAY => todo!(),
            Instruction::TSX => todo!(),
            Instruction::TXA => todo!(),
            Instruction::TXS => todo!(),
            Instruction::TYA => todo!(),
        }
    }

    /** Add the contents of a memory location to the
    accumulator together with the carry bit.
    If overflow occurs the carry bit is set,
    this enables multiple byte addition to be performed. */
    fn adc(&mut self, mode: &AddressMode) -> Option<u16> {
        let operand = self.read_memory(mode);

        let cin = self.get_flag(FLAG::Carry);
        let old_a = self.regi_a;
        let (result, cout) = self.regi_a.carrying_add(operand, cin);
        self.regi_a = result;

        self.set_flag(FLAG::Carry, cout);
        self.set_flag(FLAG::Zero, self.regi_a == 0);
        self.set_flag(FLAG::Negative, result & 0x80 != 0);

        // Signed int overflow occurs if:
        // If result (as unsigned) > 255
        // but result (as signed) not in [-128, 127], then int overflow

        // Overflown = (Operand signs match) && (Operand signs differ from result sign)
        // If operands have same sign (operand signs match, flip xor result to get True)
        let operand_signs = !(old_a ^ operand);
        // If operands have same sign as result (old_a ^ result)
        let operands_result_signs = operand_signs & (old_a ^ result);
        // If both conditions have occurred (LHS & RHS), MSB will be set.
        let overflown = operands_result_signs & (0x80) != 0;
        self.set_flag(FLAG::Overflow, overflown);

        None
    }

    /** Perform a logical and on accumulator with
        contents of a byte of memory. Sets zero flag if
        register A is zero. Sets Negative flag if bit 7
        is set.
    */
    fn and(&mut self, mode: &AddressMode) -> Option<u16> {
        let val = self.read_memory(mode);
        self.regi_a &= val;
        self.set_flag(FLAG::Zero, self.regi_a == 0);
        self.set_flag(FLAG::Negative, self.regi_a & 0x80 != 0);
        None
    }

    /** Shifts all bits at memory location one bit left.
        Clears bit 0 and puts bit 7 in the carry flag.
    */
    fn asl(&mut self, mode: &AddressMode) -> Option<u16> {
        let addr = self.get_address(mode);
        let mut v = self.memory[addr as usize];

        let msb = v & 0x80 != 0;
        v.shl_assign(1);
        v.bitand_assign(0b1111_1110);

        self.memory[addr as usize] = v;
        self.set_flag(FLAG::Carry, msb);

        None
    }

    /** Shifts all bits in accumulator register
        one bit left. Clears bit 0 and puts bit 7
        in the carry flag.
    */
    fn asl_acc(&mut self) -> Option<u16> {
        let msb = self.regi_a & 0x80 != 0;
        self.regi_a.shl_assign(1);
        self.regi_a.bitand_assign(0b1111_1110);

        self.set_flag(FLAG::Carry, msb);

        None
    }

    /** Add relative displacement to PC if carry flag is clear. */
    fn bcc(&mut self, mode: &AddressMode) -> Option<u16> {
        if !self.get_flag(FLAG::Carry) {
            Some(self.get_address(mode))
        } else {
            None
        }
    }

    /** Add relative displacement to PC if carry flag is set. */
    fn bcs(&mut self, mode: &AddressMode) -> Option<u16> {
        if self.get_flag(FLAG::Carry) {
            Some(self.get_address(mode))
        } else {
            None
        }
    }

    /** Add relative displacement to PC if zero flag is set. */
    fn beq(&mut self, mode: &AddressMode) -> Option<u16> {
        if self.get_flag(FLAG::Zero) {
            Some(self.get_address(mode))
        } else {
            None
        }
    }

    /** Test if one or more bits are set in a target memory location.
        Sets Overflow and negative flags to target value's flags.
        Sets Zero flag if the AND of A and target value is zero.
    */
    fn bit(&mut self, mode: &AddressMode) -> Option<u16> {
        let val = self.read_memory(mode);
        self.set_flag(FLAG::Zero, self.regi_a.bitand(val) == 0);

        self.set_flag(FLAG::Overflow, val.bitand(FLAG::Overflow.flag()) != 0);
        self.set_flag(FLAG::Negative, val.bitand(FLAG::Negative.flag()) != 0);
        None
    }

    /** Add relative displacement to PC if negative flag is set. */
    fn bmi(&mut self, mode: &AddressMode) -> Option<u16> {
        if self.get_flag(FLAG::Negative) {
            Some(self.get_address(mode))
        } else {
            None
        }
    }

    /** Add relative displacement to PC if zero flag is clear. */
    fn bne(&mut self, mode: &AddressMode) -> Option<u16> {
        if !self.get_flag(FLAG::Zero) {
            Some(self.get_address(mode))
        } else {
            None
        }
    }

    /** Add relative displacement to PC if negative flag is clear. */
    fn bpl(&mut self, mode: &AddressMode) -> Option<u16> {
        if !self.get_flag(FLAG::Negative) {
            Some(self.get_address(mode))
        } else {
            None
        }
    }

    /** Loads a byte of memory into the accumulator
        setting the zero and negative flags as appropriate.
    */
    fn lda(&mut self, mode: &AddressMode) -> Option<u16> {
        let val = self.read_memory(mode);

        self.regi_a = val;
        self.set_flag(FLAG::Zero, self.regi_a == 0);
        self.set_flag(FLAG::Negative, self.regi_a & 0x80 != 0);

        None
    }

    /** Set or clear `flag` based on `result`. */
    fn set_flag(&mut self, flag: FLAG, result: bool) {
        self.regi_status = if result {
            self.regi_status | flag.flag()
        } else {
            self.regi_status & !flag.flag()
        }
    }

    /** Returns true if `flag` is set, else false. */
    fn get_flag(&self, flag: FLAG) -> bool {
        (self.regi_status & flag.flag()) != 0
    }

    /** Use addressing mode `mode` to find and read
    contents of memory at a location.
     */
    fn read_memory(&mut self, mode: &AddressMode) -> u8 {
        let addr = self.get_address(mode);
        self.memory[addr as usize]
    }

    fn get_address(&mut self, mode: &AddressMode) -> u16 {
        match mode {
            // treat pc as literal
            AddressMode::Immediate => self.pc,
            // 8 bit address from only first 256 bytes (page) of memory
            AddressMode::ZeroPage => self.memory[self.pc as usize] as u16,
            // Zero Page addr + Register X value. wrapping add to ensure
            // boundary is maintainted.
            AddressMode::ZeroPageX => {
                let zero_page_addr = self.memory[self.pc as usize];
                zero_page_addr.wrapping_add(self.regi_x) as u16
            }
            // Zero Page addr + Register Y value. wrapping add to ensure
            // boundary is maintainted.
            AddressMode::ZeroPageY => {
                let zero_page_addr = self.memory[self.pc as usize];
                zero_page_addr.wrapping_add(self.regi_y) as u16
            }
            // Jump by the amount of offset (as a signed int) from
            // the following instruction.
            AddressMode::Relative => {
                let offset = (self.memory[self.pc as usize + 1]) as i8;
                (self.pc + 2).wrapping_add_signed(offset as i16)
            }
            // Full 16-bit address. Must be manually concatenated - stored
            // in Little Endian.
            AddressMode::Absolute => {
                let low_byte = self.memory[self.pc as usize] as u16;
                let high_byte = self.memory[(self.pc + 1) as usize] as u16;

                (high_byte << 8) | low_byte
            }
            // 16-bit absolute address plus Register X. Wrapping add
            // is performed to maintain bounds.
            AddressMode::AbsoluteX => {
                let low_byte = self.memory[self.pc as usize] as u16;
                let high_byte = self.memory[(self.pc + 1) as usize] as u16;

                let absolute_addr = (high_byte << 8) | low_byte;

                absolute_addr.wrapping_add(self.regi_x as u16)
            }
            // 16-bit absolute address plus Register Y. Wrapping add
            // is performed to maintain bounds.
            AddressMode::AbsoluteY => {
                let low_byte = self.memory[self.pc as usize] as u16;
                let high_byte = self.memory[(self.pc + 1) as usize] as u16;

                let absolute_addr = (high_byte << 8) | low_byte;

                absolute_addr.wrapping_add(self.regi_y as u16)
            }
            // 16-bit addr points to the actual desired address. Construct
            // initial address and then put together desired address.
            AddressMode::Indirect => {
                let target_addr_low = self.memory[self.pc as usize] as u16;
                let target_addr_high = self.memory[(self.pc + 1) as usize] as u16;

                let target_addr = ((target_addr_high << 8) | target_addr_low) as usize;

                let actual_addr_low = self.memory[target_addr] as u16;
                let actual_addr_high = self.memory[target_addr + 1] as u16;

                (actual_addr_high << 8) | actual_addr_low
            }
            // Obtain zero page address and add Register X value to it.
            // Result points to actual 16 bit instruction.
            AddressMode::IndexedIndirect => {
                let zero_page_addr = self.memory[self.pc as usize];
                let ptr = zero_page_addr.wrapping_add(self.regi_x) as usize;

                // Need a wrapping add on the pointer to
                // ensure addr stays on page 0
                let actual_addr_low = self.memory[ptr] as u16;
                let actual_addr_high = self.memory[ptr.wrapping_add(1)] as u16;

                (actual_addr_high << 8) | actual_addr_low
            }
            //  Obtain zero page address. It points to actual 16 bit instruction.
            //  Add Register Y to final 16 bit address.
            //  Maintain bounds w/ wrapping add.
            AddressMode::IndirectIndexed => {
                let zero_page_addr = self.memory[self.pc as usize] as usize;

                // Need a wrapping add on the pointer to
                // ensure addr stays on page 0
                let low = self.memory[zero_page_addr] as u16;
                let high = self.memory[zero_page_addr.wrapping_add(1)] as u16;

                let res_addr = (high << 8) | low;
                res_addr.wrapping_add(self.regi_y as u16)
            }
            AddressMode::None => 0u16,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    // ----------------- ADC Tests ----------------- //
    mod adc_tests {
        use super::*;
        /** ADC - Immediate add to accumulator is correct */
        #[test]
        fn test_0x69_adc_immediate() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0x69, 0x1a, 0x00]);
            cpu.run();
            assert_eq!(cpu.regi_a, 0x1a)
        }

        /** ADC - Carry flag set on overflow */
        #[test]
        fn test_0x69_adc_carry_flag() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0x80, 0x69, 0x80, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 1 == 1);
            println!("Register a: {}", cpu.regi_a);
        }

        /** ADC - Zero flag set when A = 0 */
        #[test]
        fn test_0x69_adc_zero_flag() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0x69, 0x00, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 0b0000_0010 == 0b10);
        }

        /** ADC - Overflow flag set on signed overflow */
        #[test]
        fn test_0x69_adc_overflow_flag_signed_overflow() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0xff, 0x69, 0x80, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 0b0100_0000 != 0);
        }

        /** ADC - Overflow flag not set on regular overflow */
        #[test]
        fn test_0x69_adc_overflow_flag_reg_overflow() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0xff, 0x69, 0x1, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 0b0100_0000 == 0);
        }

        /** ADC - Negative flag set when result between [128, 255] */
        #[test]
        fn test_0x69_adc_negative_flag_bound_result() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0xf5, 0x69, 0x2, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 0x80 != 0);
        }

        /** ADC - Negative flag not set when result > 255 */
        #[test]
        fn test_0x69_adc_negative_flag_unbound_result() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0xff, 0x69, 0x1, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 0x80 == 0);
        }
    }

    // ----------------- AND Tests ----------------- //
    mod and_tests {
        use super::*;

        /** AND - Immediate AND with memory location contents and accumulator. */
        #[test]
        fn test_0x29_and_immediate() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0x22, 0x29, 0x12, 0x00]);
            cpu.run();
            assert_eq!(cpu.regi_a, 0x02);
            assert!(!cpu.get_flag(FLAG::Zero));
            assert!(!cpu.get_flag(FLAG::Negative));
        }

        /** AND - Zero Page AND with memory location contents and accumulator. */
        #[test]
        fn test_0x25_and_zero_page() {
            let mut cpu = Cpu::new();
            cpu.memory[0x04] = 0x12;
            cpu.load(vec![0xa9, 0x22, 0x25, 0x04, 0x00]);
            cpu.run();
            assert_eq!(cpu.regi_a, 0x02);
            assert!(!cpu.get_flag(FLAG::Zero));
            assert!(!cpu.get_flag(FLAG::Negative));
        }
    }

    // ----------------- ASL Tests ----------------- //
    mod asl_tests {}

    // ----------------- BCC Tests ----------------- //
    mod bcc_tests {}

    // ----------------- BCS Tests ----------------- //
    mod bcs_tests {}

    // ----------------- BEQ Tests ----------------- //
    mod beq_tests {}

    // ----------------- BIT Tests ----------------- //
    mod bit_tests {}

    // ----------------- BMI Tests ----------------- //
    mod bmi_tests {}

    // ----------------- BNE Tests ----------------- //
    mod bne_tests {}

    // ----------------- BPL Tests ----------------- //
    mod bpl_tests {}

    // ----------------- LDA Tests ----------------- //
    mod lda_tests {
        use super::*;
        /** LDA - Immediate add to accumulator */
        #[test]
        fn test_0xa9_lda_immediate_load_data() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0x05, 0x00]);
            cpu.run();
            assert_eq!(cpu.regi_a, 0x05);
            assert!(cpu.regi_status & 0b0000_0010 == 0);
            assert!(cpu.regi_status & 0b1000_0000 == 0);
        }

        /** LDA - Zero flag is set when A = 0 */
        #[test]
        fn test_0xa9_lda_zero_flag() {
            let mut cpu = Cpu::new();
            cpu.load(vec![0xa9, 0x00, 0x00]);
            cpu.run();
            assert!(cpu.regi_status & 0b0000_0010 == 0b10);
        }
    }

    // #[test]
    // fn test_5_ops_working_together() {
    //     let mut cpu = Cpu::new();
    //     cpu.load(vec![0xa9, 0xc0, 0xaa, 0xe8, 0x00]);
    //     cpu.run();
    //     assert_eq!(cpu.regi_x, 0xc1)
    // }

    // #[test]
    // fn test_inx_overflow() {
    //     let mut cpu = Cpu::new();
    //     cpu.regi_x = 0xff;
    //     cpu.load(vec![0xe8, 0xe8, 0x00]);
    //     cpu.run();
    //     assert_eq!(cpu.regi_x, 1)
    // }
}
