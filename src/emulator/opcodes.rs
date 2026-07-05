use std::{collections::HashMap, sync::LazyLock};

pub static OPCODES: LazyLock<HashMap<u8, OpCode>> = LazyLock::new(|| {
    HashMap::from([
        // ---------------------- BEGIN BRK ----------------------  //
        (0x00, OpCode::new(0x00, Instruction::BRK, AddressMode::None)),
        // ---------------------- BEGIN LDA ----------------------  //
        (
            0xA9,
            OpCode::new(0xa9, Instruction::LDA, AddressMode::Immediate),
        ),
        (
            0xA5,
            OpCode::new(0xA5, Instruction::LDA, AddressMode::ZeroPage),
        ),
        (
            0xB5,
            OpCode::new(0xB5, Instruction::LDA, AddressMode::ZeroPageX),
        ),
        (
            0xAD,
            OpCode::new(0xAD, Instruction::LDA, AddressMode::Absolute),
        ),
        (
            0xBD,
            OpCode::new(0xBD, Instruction::LDA, AddressMode::AbsoluteX),
        ),
        (
            0xB9,
            OpCode::new(0xB9, Instruction::LDA, AddressMode::AbsoluteY),
        ),
        (
            0xA1,
            OpCode::new(0xA1, Instruction::LDA, AddressMode::IndexedIndirect),
        ),
        (
            0xB1,
            OpCode::new(0xB1, Instruction::LDA, AddressMode::IndirectIndexed),
        ),
        // ---------------------- BEGIN ADC ---------------------- //
        (
            0x69,
            OpCode::new(0x69, Instruction::ADC, AddressMode::Immediate),
        ),
        (
            0x65,
            OpCode::new(0x65, Instruction::ADC, AddressMode::ZeroPage),
        ),
        (
            0x75,
            OpCode::new(0x75, Instruction::ADC, AddressMode::ZeroPageX),
        ),
        (
            0x6D,
            OpCode::new(0x6D, Instruction::ADC, AddressMode::Absolute),
        ),
        (
            0x7D,
            OpCode::new(0x7D, Instruction::ADC, AddressMode::AbsoluteX),
        ),
        (
            0x79,
            OpCode::new(0x79, Instruction::ADC, AddressMode::AbsoluteY),
        ),
        (
            0x61,
            OpCode::new(0x61, Instruction::ADC, AddressMode::IndexedIndirect),
        ),
        (
            0x71,
            OpCode::new(0x71, Instruction::ADC, AddressMode::AbsoluteY),
        ),
    ])
});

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
    /** No addressing */
    None,
}

#[allow(dead_code, clippy::upper_case_acronyms)]
pub enum Instruction {
    ADC,
    AND,
    ASL,
    BCC,
    BCS,
    BEQ,
    BIT,
    BMI,
    BNE,
    BPL,
    BRK,
    BVC,
    BVS,
    CLC,
    CLD,
    CLI,
    CLV,
    CMP,
    CPX,
    CPY,
    DEC,
    DEX,
    DEY,
    EOR,
    INC,
    INX,
    INY,
    JMP,
    JSR,
    LDA,
    LDX,
    LDY,
    LSR,
    NOP,
    ORA,
    PHA,
    PHP,
    PLA,
    PLP,
    ROL,
    ROR,
    RTI,
    RTS,
    SBC,
    SEC,
    SED,
    SEI,
    STA,
    STX,
    STY,
    TAX,
    TAY,
    TSX,
    TXA,
    TXS,
    TYA,
}

pub struct OpCode {
    /** Opcode's hex representation. */
    pub hexcode: u8,
    /** The name of the instruction. */
    pub instruction_name: Instruction,
    /** The address mode for the instruction. */
    pub address_mode: AddressMode,
}

impl OpCode {
    pub fn new(hexcode: u8, instruction_name: Instruction, address_mode: AddressMode) -> Self {
        Self {
            hexcode,
            instruction_name,
            address_mode,
        }
    }
}
