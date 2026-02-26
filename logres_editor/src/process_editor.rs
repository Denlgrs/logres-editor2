use std::collections::HashMap;
use std::ffi::c_void;
use std::mem;

use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::ProcessStatus::*;
use crate::utils::*;

pub fn write_process_memory(process_handle: HANDLE, address: usize, data_to_write: Vec<u8>) {
        unsafe {
                change_protect_to_readwrite(process_handle, address);

                WriteProcessMemory(
                        process_handle,
                        address as *const c_void,
                        data_to_write.as_ptr() as *const c_void,
                        data_to_write.len(),
                        None
                ).unwrap();
        }
}

pub fn read_process_memory(process_handle: HANDLE, address: usize, length: usize) -> Vec<u8> {
        unsafe {
                change_protect_to_readwrite(process_handle, address);

                let data_read: [u8; 1024] = [0; 1024];
                let mut read_length: usize = Default::default();
                ReadProcessMemory(
                        process_handle,
                        address as *const c_void,
                        data_read.as_ptr() as *mut c_void,
                        length,
                        Some(&mut read_length)
                ).unwrap();

                return data_read[0..read_length].to_vec();
        }
}

pub fn change_protect_to_readwrite(process_handle:HANDLE , address: usize){
	// 保護状態変更
	let mut mbi: MEMORY_BASIC_INFORMATION = Default::default();
	unsafe {
		VirtualQueryEx(process_handle, Some(address as *const c_void) , &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
		VirtualProtectEx(process_handle, mbi.BaseAddress, mbi.RegionSize, PAGE_READWRITE, &mut mbi.Protect).unwrap();
	}
}

pub fn open_process(pid: u32) -> windows::Win32::Foundation::HANDLE {
        unsafe {
                return OpenProcess(PROCESS_ALL_ACCESS, false, pid).unwrap();
        }
}

pub fn close_handle(handle: HANDLE) {
        unsafe {
                CloseHandle(handle).unwrap();
        }
}

pub fn open_thread(thread_id: u32) -> HANDLE {
        unsafe {
                return OpenThread(THREAD_ALL_ACCESS, false, thread_id).unwrap();
        }
}

pub fn get_thread_context32(thread_handle:HANDLE) -> WOW64_CONTEXT {
        unsafe {
                let mut context: WOW64_CONTEXT = Default::default();
                context.ContextFlags = WOW64_CONTEXT_FULL | WOW64_CONTEXT_DEBUG_REGISTERS;
                Wow64GetThreadContext(thread_handle, &mut context).unwrap();
                return context;
        }
}

pub fn set_thread_context32(thread_handle: HANDLE, context: WOW64_CONTEXT) {
        unsafe {
                Wow64SetThreadContext(thread_handle, &context).unwrap();
        }
}

pub fn get_process_modules(process_handle: HANDLE) -> Vec<HMODULE> {
        let mut process_modules: [HMODULE; 200] = [Default::default(); 200];

        unsafe {
                let mut needed:u32 = Default::default();
                let cb:u32 = (process_modules.len() * std::mem::size_of::<HMODULE>()) as u32;

                EnumProcessModules(
                        process_handle,
                        process_modules.as_mut_ptr(),
                        cb,
                        &mut needed,
                ).unwrap();

                let module_count = needed as usize / std::mem::size_of::<HMODULE>();

                return process_modules[0..module_count].to_vec();
        }
}

pub fn get_modules_names_and_handle(process_handle: HANDLE)  -> HashMap<String, windows::Win32::Foundation::HMODULE> {
        let modules = get_process_modules(process_handle);
        let module_names:Vec<String> = modules.iter()
                                                .map(|&module| get_module_name(process_handle, module))
                                                .collect();

        let process_modules_names: HashMap<String, HMODULE> = module_names.iter().zip(modules.iter()).map(|(s, h)| (s.clone(), *h)).collect();

        return process_modules_names
}

pub fn get_module_name(process_handle: HANDLE, module_handle: HMODULE) -> String {
        let module_name:&mut [u8] = &mut [Default::default(); 200];

        unsafe {
                let name_length = GetModuleBaseNameA(
                                process_handle,
                                module_handle,
                                module_name
                );

                return slice_to_String(module_name, name_length);
        }
}

pub fn get_process_name(process_handle: HANDLE) -> String {
        let process_name:&mut [u8] = &mut [Default::default(); 1024];

        unsafe {
                let name_length = GetModuleBaseNameA(
                                process_handle,
                                None,
                                process_name
                );

                return slice_to_String(process_name, name_length);
        }
}

pub fn get_processes_id() -> Vec<u32> {
        unsafe {
                let mut processes_id: [u32; 1024] = [0; 1024];
                let mut bytes_needed: u32 = Default::default();
                EnumProcesses(processes_id.as_mut_ptr(), mem::size_of::<[u32; 1024]>() as u32, &mut bytes_needed).unwrap();

                let process_count = bytes_needed as usize / mem::size_of::<u32>() as usize;
                return processes_id[0..process_count].to_vec();
        }
}

pub fn get_process_id_from_process_name(target_process_name: String) -> Result<u32, String> {
        let processes_id = get_processes_id();

        for &pid in processes_id.iter() {
                unsafe {
                        match OpenProcess(PROCESS_ALL_ACCESS, false, pid) {
                                Ok(process_handle) => {
                                        if pid == 0 {continue;}
                                        let process_name = get_process_name(process_handle);
                                        close_handle(process_handle);
                                        if process_name == target_process_name {
                                                return Ok(pid);
                                        }
                                },
                                Err(_) => {continue;}
                        }
                }

        }

        return Err("プロセスが見つかりません。".to_string());
}