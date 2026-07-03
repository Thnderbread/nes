// NOTE Status -
// N(egative) - 7 | O(V)erflow - 6 | - | B(reak) - 4 | D(ecimal Mode) - 3 | I(nterrupt Disable) - 2 | Z(ero flag) - 1 | C(arry) flag - 0

const MEMORY_SIZE: usize = 2048; // bytes of memory
#[allow(unused)]
const PROGRAM_STARTING_ADDR: usize = 0;

#[allow(dead_code)]
pub enum AddressMode {
    /** Treats given value as a literal. */
    Immediate,
    /** An 8 bit address. Can thus only refer to addresses [0, 255]. */
    ZeroPage,
    /** Adds Register X to given Zero Page address. */
    ZeroPageX,
    /** Adds Register Y to given Zero Page address. */
    ZeroPageY,
    /** Jumps ahead by an offset from the following instruction. */
    Relative,
    /** Directly given a 16 bit address. */
    Absolute,
    /** Adds Register X to given 16 bit address. */
    AbsoluteX,
    /** Adds Register Y to the given 16 bit address. */
    AbsoluteY,
    /** The given 16 bit address points to the desired 16 bit address. */
    Indirect,
    /** Adds Register X to the given Zero Page addr, then uses the result as a pointer to the LSB of a 16 bit address. */
    IndexedIndirect,
    /** Finds the desired 16 bit address via the given Zero Page addr. Adds Register Y to that address.
     */
    IndirectIndexed,
}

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

    fn load_program_to_memory(&mut self, program: &[u8]) {
        for (ptr, byte) in program.iter().enumerate() {
            self.memory[ptr] = *byte;
        }
    }

    /** Decodes and executes `op` */
    fn dex(&mut self, op: u8) {
        match op {
            0xA9 => self.lda(self.memory[(self.pc) as usize]),
            0x69 => self.adc(self.memory[self.pc as usize]),
            _ => todo!(),
        }
    }

    /** Fetch next opcode and increment PC */
    fn fetch_next_op(&mut self) -> u8 {
        let op = self.memory[self.pc as usize];
        self.pc += 1;

        op
    }

    pub fn run(&mut self, program: Vec<u8>) {
        self.load_program_to_memory(&program);
        loop {
            let op = self.fetch_next_op();
            if op == 0x00 {
                break;
            };
            self.dex(op);
        }
    }

    /** Loads a byte of memory into the accumulator
     * setting the zero and negative flags as appropriate. */
    fn lda(&mut self, n: u8) {
        self.regi_a = n;
        if self.regi_a == 0 {
            self.regi_status |= 0b0000_0010;
        } else {
            self.regi_status &= 0b1111_1101;
        }
        if self.regi_a & 0b1000_0000 != 0 {
            self.regi_status |= 0b1000_0000;
        } else {
            self.regi_status &= 0b0111_1111;
        }

        self.pc += 1;
    }

    /** Add the contents of a memory location to the
     * accumulator together with the carry bit.
     * If overflow occurs the carry bit is set,
     * this enables multiple byte addition to be performed. */
    fn adc(&mut self, n: u8) {
        let cin = self.regi_status & 1 == 1; // isolate lsb - carry flag
        let old_a = self.regi_a;
        let (sum, cout) = self.regi_a.carrying_add(n, cin);
        self.regi_a = sum;

        // set carry flag if overflow from bit 7
        // (i.e. carry out)
        if cout {
            self.regi_status |= 1;
        } else {
            self.regi_status &= 0b1111_1110
        }

        // set zero flag if A = 0
        if self.regi_a == 0 {
            self.regi_status |= 0b0000_0010;
        } else {
            self.regi_status &= 0b1111_1101;
        }

        // set negative flag if bit 7 of result is set
        if sum & 0b1000_0000 != 0 {
            self.regi_status |= 0b1000_0000;
        } else {
            self.regi_status &= 0b0111_1111;
        }

        // Lol. The hours of researching to understand this.
        // The overflow bit should be set if the result of
        // a math operation causes a signed integer overflow
        // (invalid 2s complement result).

        // This can be checked either by:
        // - Comparing the operands' MSB with result MSB
        //  - (If they have the same sign but differ from res)
        // - Comparing bit 7 cin with bit 7 cout.

        // If they match, the math between the lower bits &
        // sign is consistent, no signed overflow occurred.
        // If they differ, it means the sign bit
        // is inconsistent with the math of the lower bits,
        // and cannot be represented as intended.

        // 1. if signs are the same. (negate in order to obtain a mask for step 3)
        // 2. if signs (represented by a) match result.
        // 3. Lhs & Rhs yields whether the signs match.
        // 4. & w/ 128 to get MSB. If 1, there was overflow.
        // e.g.:
        // a == b -> 1 (operand signs / MSBs match)
        // a != res -> 1 (operand signs / MSBs don't match result MSB)
        // Another way to consider this:
        // If result (unsigned) > 255
        // but result (signed) [-128, 127], then int overflow
        if !(old_a ^ n) & (old_a ^ self.regi_a) & 0b1000_0000 != 0 {
            self.regi_status |= 0b0100_0000;
        } else {
            self.regi_status &= 0b1011_1111;
        }

        self.pc += 1;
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
                let low_byte = self.memory[self.pc as usize];
                let high_byte = self.memory[(self.pc + 1) as usize];

                let absolute_addr = ((high_byte << 8) | low_byte) as u16;

                absolute_addr.wrapping_add(self.regi_x as u16)
            }
            // 16-bit absolute address plus Register Y. Wrapping add
            // is performed to maintain bounds.
            AddressMode::AbsoluteY => {
                let low_byte = self.memory[self.pc as usize];
                let high_byte = self.memory[(self.pc + 1) as usize];

                let absolute_addr = ((high_byte << 8) | low_byte) as u16;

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
        }
    }
}

// Loading program into memory is dumb because
// It's just copying all that over, using it
// directly makes more sense and is more efficient

#[cfg(test)]
mod test {
    use super::*;

    // ----------------- LDA Tests ----------------- //
    mod lda_tests {
        use super::*;
        /** LDA - Immediate add to accumulator */
        #[test]
        fn test_0xa9_lda_immediate_load_data() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0x05, 0x00]);
            assert_eq!(cpu.regi_a, 0x05);
            assert!(cpu.regi_status & 0b0000_0010 == 0b00);
            assert!(cpu.regi_status & 0b1000_0000 == 0);
        }

        /** LDA - Zero flag is set when A = 0 */
        #[test]
        fn test_0xa9_lda_zero_flag() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0x00, 0x00]);
            assert!(cpu.regi_status & 0b0000_0010 == 0b10);
        }
    }

    // ----------------- ADC Tests ----------------- //
    mod adc_tests {
        use super::*;
        /** ADC - Immediate add to accumulator is correct */
        #[test]
        fn test_0x69_adc_immediate() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0x69, 0x1a, 0x00]);
            assert_eq!(cpu.regi_a, 0x1a)
        }

        /** ADC - Carry flag set on overflow*/
        #[test]
        fn test_0x69_adc_carry_flag() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0x80, 0x69, 0x80, 0x00]);
            assert!(cpu.regi_status & 1 == 1);
            println!("Register a: {}", cpu.regi_a);
        }

        /** ADC - Zero flag set when A = 0 */
        #[test]
        fn test_0x69_adc_zero_flag() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0x69, 0x00, 0x00]);
            assert!(cpu.regi_status & 0b0000_0010 == 0b10);
        }

        /** ADC - Overflow flag set on signed overflow */
        #[test]
        fn test_0x69_adc_overflow_flag_signed_overflow() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0xff, 0x69, 0x80, 0x00]);
            assert!(cpu.regi_status & 0b0100_0000 != 0);
        }

        /** ADC - Overflow flag not set on regular overflow */
        #[test]
        fn test_0x69_adc_overflow_flag_reg_overflow() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0xff, 0x69, 0x1, 0x00]);
            assert!(cpu.regi_status & 0b0100_0000 == 0);
        }

        /** ADC - Negative flag set when result [128, 255] */
        #[test]
        fn test_0x69_adc_negative_flag_bound_result() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0xf5, 0x69, 0x2, 0x00]);
            assert!(cpu.regi_status & 0x80 != 0);
        }

        /** ADC - Negative flag not set when result > 255 */
        #[test]
        fn test_0x69_adc_negative_flag_unbound_result() {
            let mut cpu = Cpu::new();
            cpu.run(vec![0xa9, 0xff, 0x69, 0x1, 0x00]);
            assert!(cpu.regi_status & 0x80 == 0);
        }
    }
}

// Pass in addressing mode
// function itself will fetch data based on mode
// e.g. adc(mode::immediate) => val = match mode { im = fetch_val_immediate }
