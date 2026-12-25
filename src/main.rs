use nix::libc::user_regs_struct;
use nix::sys::ptrace;
use nix::sys::wait::{WaitStatus, waitpid};
use nix::unistd::{ForkResult, execvp, fork, Pid};
use std::ffi::CString;
//readregister value
fn read_rip(child:Pid) -> Option<u64> {
    match ptrace::getregs(child) {
                Ok(ok) => {
                    Some(ok.rip)
                }
                Err(_error) => {
                   None
                }
            }
}

fn main() {
    match unsafe { fork() }.unwrap() {
        ForkResult::Parent { child } => {
            println!("{:?}",waitpid(child,None));  // rip = 64bits register instruction pointer
            let rip1 = read_rip(child).unwrap();
            println!("{:?}",read_rip(child));
            ptrace::step(child,None).unwrap();
            waitpid(child,None).unwrap();
            let rip2 = read_rip(child).unwrap();
            println!("{:?}",read_rip(child));
            println!("{}",rip2-rip1);
            
            ptrace::cont(child,None).unwrap();
            waitpid(child,None).unwrap();
        }

        ForkResult::Child => {
            ptrace::traceme().unwrap();
            let program = CString::new("ls").unwrap();
            let args = [program.clone(),CString::new("--color=auto").unwrap()];
            execvp(&program, &args).unwrap();
            
        }
    }
}