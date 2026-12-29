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

fn main() {
    match unsafe { fork() }.unwrap() {
        ForkResult::Parent { child } => {
            println!("{:?}", waitpid(child, None)); // rip = 64bits register instruction pointer
            //rsp = register stack pointer something new on the stack decreases it by 8byte on 64big procoesser
            println!("{:?}", read_rip(child));
            
                ptrace::step(child, None).unwrap();
                waitpid(child, None).unwrap();
                println!("rsp = {:?}", read_rsp(child));
                println!("rip = {:?}", read_rip(child));

                ptrace::step(child, None).unwrap();
                waitpid(child, None).unwrap();
                println!("rsp = {:?}", read_rsp(child));
                println!("rip = {:?}", read_rip(child)); 
                let rsp = read_rsp(child).unwrap();
                let address_type_rsp = rsp as AddressType;
                println!("{:?}",ptrace::read(child,address_type_rsp).unwrap());
            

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
