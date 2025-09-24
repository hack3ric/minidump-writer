use {
    super::CrashContext,
    crate::{minidump_cpu::{RawContextCPU, FP_REG_COUNT}, minidump_format::format},
};

impl CrashContext {
    pub fn get_instruction_pointer(&self) -> usize {
        self.inner.context.uc_mcontext.__gregs[0] as usize
    }

    pub fn get_stack_pointer(&self) -> usize {
        self.inner.context.uc_mcontext.__gregs[2] as usize
    }

    pub fn fill_cpu_context(&self, out: &mut RawContextCPU) {
        out.context_flags = format::ContextFlagsRiscv64::CONTEXT_RISCV64_FULL.bits() as u32;

        {
            let gregs = &self.inner.context.uc_mcontext.__gregs;
            out.pc = gregs[0];
            out.ra = gregs[1];
            out.sp = gregs[2];
            out.gp = gregs[3];
            out.tp = gregs[4];
            out.t0 = gregs[5];
            out.t1 = gregs[6];
            out.t2 = gregs[7];
            out.s0 = gregs[8];
            out.s1 = gregs[9];
            out.a0 = gregs[10];
            out.a1 = gregs[11];
            out.a2 = gregs[12];
            out.a3 = gregs[13];
            out.a4 = gregs[14];
            out.a5 = gregs[15];
            out.a6 = gregs[16];
            out.a7 = gregs[17];
            out.s2 = gregs[18];
            out.s3 = gregs[19];
            out.s4 = gregs[20];
            out.s5 = gregs[21];
            out.s6 = gregs[22];
            out.s7 = gregs[23];
            out.s8 = gregs[24];
            out.s9 = gregs[25];
            out.s10 = gregs[26];
            out.s11 = gregs[27];
            out.t3 = gregs[28];
            out.t4 = gregs[29];
            out.t5 = gregs[30];
            out.t6 = gregs[31];
        }

        // Breakpad only supports RISCV64 with 64 bit floating point.
        {
            let fs = unsafe { &self.inner.float_state.__d };
            out.float_save.fpcsr = fs.__fcsr;
            out.float_save.fpregs[..FP_REG_COUNT].copy_from_slice(&fs.__f[..FP_REG_COUNT]);
        }
    }
}
