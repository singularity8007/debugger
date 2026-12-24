use nix::sys::ptrace;
use nix::sys::wait::{WaitStatus, waitpid};
use nix::unistd::{ForkResult, execvp, fork};
use std::ffi::CString;
fn main() {
    match unsafe { fork() }.unwrap() {
        ForkResult::Parent { child } => {
            println!("{:?}",waitpid(child,None));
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
