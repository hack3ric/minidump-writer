use {
    super::{CommonThreadInfo, NT_Elf, Pid, ThreadInfoError},
    crate::minidump_cpu::{RawContextCPU, FP_REG_COUNT},
    libc::{c_uint, c_ulonglong, user_regs_struct},
    nix::sys::ptrace,
};

type Result<T> = std::result::Result<T, ThreadInfoError>;

#[repr(C)]
#[derive(Clone, Copy)]
pub union __riscv_mc_fp_state {
    pub __f: __riscv_mc_f_ext_state,
    pub __d: __riscv_mc_d_ext_state,
    pub __q: __riscv_mc_q_ext_state,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct __riscv_mc_f_ext_state {
    pub __f: [c_uint; 32],
    pub __fcsr: c_uint,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct __riscv_mc_d_ext_state {
    pub __f: [c_ulonglong; 32],
    pub __fcsr: c_uint,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[repr(align(16))]
pub struct __riscv_mc_q_ext_state {
    pub __f: [c_ulonglong; 64],
    pub __fcsr: c_uint,
    pub __glibc_reserved: [c_uint; 3],
}

#[derive(Debug)]
pub struct ThreadInfoRiscv64 {
    pub stack_pointer: usize,
    pub tgid: Pid, // thread group id
    pub ppid: Pid, // parent process
    pub regs: user_regs_struct,
    // Breakpad only supports RISCV64 with 64 bit floating point.
    pub fpregs: __riscv_mc_d_ext_state,
}

impl CommonThreadInfo for ThreadInfoRiscv64 {}

impl ThreadInfoRiscv64 {
    // nix currently doesn't support PTRACE_GETFPREGS, so we have to do it ourselves
    fn getfpregs(pid: Pid) -> Result<__riscv_mc_d_ext_state> {
        Self::ptrace_get_data_via_io(
            0x4204 as ptrace::RequestType, // PTRACE_GETREGSET
            Some(NT_Elf::NT_PRFPREGSET),
            nix::unistd::Pid::from_raw(pid),
        )
    }

    // nix currently doesn't support PTRACE_GETREGS, so we have to do it ourselves
    fn getregs(pid: Pid) -> Result<user_regs_struct> {
        Self::ptrace_get_data_via_io(
            0x4204 as ptrace::RequestType, // PTRACE_GETREGSET
            Some(NT_Elf::NT_PRSTATUS),
            nix::unistd::Pid::from_raw(pid),
        )
    }

    pub fn get_instruction_pointer(&self) -> usize {
        self.regs.pc as usize
    }

    pub fn fill_cpu_context(&self, out: &mut RawContextCPU) {
        out.context_flags =
            crate::minidump_format::format::ContextFlagsRiscv64::CONTEXT_RISCV64_FULL.bits();

        out.pc = self.regs.pc;
        out.ra = self.regs.ra;
        out.sp = self.regs.sp;
        out.gp = self.regs.gp;
        out.tp = self.regs.tp;
        out.t0 = self.regs.t0;
        out.t1 = self.regs.t1;
        out.t2 = self.regs.t2;
        out.s0 = self.regs.s0;
        out.s1 = self.regs.s1;
        out.a0 = self.regs.a0;
        out.a1 = self.regs.a1;
        out.a2 = self.regs.a2;
        out.a3 = self.regs.a3;
        out.a4 = self.regs.a4;
        out.a5 = self.regs.a5;
        out.a6 = self.regs.a6;
        out.a7 = self.regs.a7;
        out.s2 = self.regs.s2;
        out.s3 = self.regs.s3;
        out.s4 = self.regs.s4;
        out.s5 = self.regs.s5;
        out.s6 = self.regs.s6;
        out.s7 = self.regs.s7;
        out.s8 = self.regs.s8;
        out.s9 = self.regs.s9;
        out.s10 = self.regs.s10;
        out.s11 = self.regs.s11;
        out.t3 = self.regs.t3;
        out.t4 = self.regs.t4;
        out.t5 = self.regs.t5;
        out.t6 = self.regs.t6;

        out.float_save.fpcsr = self.fpregs.__fcsr;
        out.float_save.fpregs[..FP_REG_COUNT].copy_from_slice(&self.fpregs.__f[..FP_REG_COUNT]);
    }

    pub fn create_impl(_pid: Pid, tid: Pid) -> Result<Self> {
        let (ppid, tgid) = Self::get_ppid_and_tgid(tid)?;
        let regs = Self::getregs(tid)?;
        let fpregs = Self::getfpregs(tid).unwrap_or(Default::default());

        let stack_pointer = regs.sp as usize;

        Ok(ThreadInfoRiscv64 {
            stack_pointer,
            tgid,
            ppid,
            regs,
            fpregs,
        })
    }
}
