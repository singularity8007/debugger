use nix::libc::user_regs_struct;
use nix::sys::ptrace::{self, AddressType};
use nix::sys::wait::{WaitStatus, waitpid};
use nix::unistd::{ForkResult, Pid, execvp, fork};
use std::ffi::CString;
//readregister value
fn read_rip(child: Pid) -> Option<u64> {
    match ptrace::getregs(child) {
        Ok(ok) => Some(ok.rip),
        Err(_error) => None,
    }
}
fn read_rsp(child: Pid) -> Option<u64> {
    match ptrace::getregs(child) {
        Ok(ok) => Some(ok.rsp),
        Err(_error) => None,
    }
}
// 1 is actually 0001
// F is actually 1111
// FF is 8 bits and we need 64 bits for 8 bytes
// int3/CC is 1 byte long and causes the cpu to trigger SIGTRAP and you need to reset its registers where
// rip is the rip after SIGTRAP/int3 -1. and also write back the old data you changed in this case its retadd_value
fn main() {
    match unsafe { fork() }.unwrap() {
        ForkResult::Parent { child } => {
            println!("{:?}", waitpid(child, None)); // rip = 64bits register instruction pointer
            //rsp = register stack pointer something new on the stack decreases it by 8byte on 64big procoesser
            println!("{:?}", read_rip(child));

            ptrace::step(child, None).unwrap();
            waitpid(child, None).unwrap();
            println!("\nrsp = {:?}", read_rsp(child));
            println!("\nrip = {:?}", read_rip(child));

            ptrace::step(child, None).unwrap();
            waitpid(child, None).unwrap();
            println!("\nrsp = {:?}", read_rsp(child));
            println!("\nrip = {:?}", read_rip(child));
            let rsp = read_rsp(child).unwrap();
            let return_address = ptrace::read(child, rsp as AddressType).unwrap();
            println!("return address = {:X}", return_address);
            let retadd_value = ptrace::read(child, return_address as AddressType).unwrap();
            println!("return address value = {:X}", retadd_value);
            let changed_value1 = retadd_value & !0xFF;
            let hex_end = changed_value1 | 0xCC;
            println!("{:X}", hex_end);
            ptrace::write(child, return_address as AddressType, hex_end).unwrap();

            ptrace::cont(child, None).unwrap();
            println!("{:?}", waitpid(child, None).unwrap());
            println!("\nrip = {:?}", read_rip(child));
            ptrace::write(child, return_address as AddressType, retadd_value).unwrap();
            let mut regs = ptrace::getregs(child).unwrap();
            regs.rip = regs.rip - 1;
            ptrace::setregs(child, regs).unwrap();
            ptrace::cont(child, None).unwrap();
            waitpid(child, None).unwrap();
        }

        ForkResult::Child => {
            ptrace::traceme().unwrap();
            let program = CString::new("ls").unwrap();
            let args = [program.clone(), CString::new("--color=auto").unwrap()];
            execvp(&program, &args).unwrap();
        }
    }
}
