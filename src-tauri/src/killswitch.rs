#[cfg(windows)]
mod imp {
    use crate::i18n::AppMessage;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct FwpmDisplayData0 {
        name: *mut u16,
        description: *mut u16,
    }

    #[repr(C)]
    struct FwpByteBlob {
        size: u32,
        data: *mut u8,
    }

    #[repr(C)]
    struct FwpmSession0 {
        session_key: Guid,
        display_data: FwpmDisplayData0,
        flags: u32,
        txn_wait_timeout_in_msec: u32,
        process_id: u32,
        sid: *mut c_void,
        username: *mut u16,
        kernel_mode: i32,
    }

    #[repr(C)]
    struct FwpmSublayer0 {
        sub_layer_key: Guid,
        display_data: FwpmDisplayData0,
        flags: u32,
        provider_key: *mut Guid,
        provider_data: FwpByteBlob,
        weight: u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FwpValue0 {
        value_type: u32,
        value: u64,
    }

    #[repr(C)]
    struct FwpV4AddrAndMask {
        addr: u32,
        mask: u32,
    }

    #[repr(C)]
    struct FwpV6AddrAndMask {
        addr: [u8; 16],
        prefix_length: u8,
    }

    #[repr(C)]
    struct FwpmFilterCondition0 {
        field_key: Guid,
        match_type: u32,
        condition_value: FwpValue0,
    }

    #[repr(C)]
    struct FwpmAction0 {
        action_type: u32,
        filter_type_or_callout: Guid,
    }

    #[repr(C)]
    struct FwpmFilter0 {
        filter_key: Guid,
        display_data: FwpmDisplayData0,
        flags: u32,
        provider_key: *mut Guid,
        provider_data: FwpByteBlob,
        layer_key: Guid,
        sub_layer_key: Guid,
        weight: FwpValue0,
        num_filter_conditions: u32,
        filter_condition: *mut FwpmFilterCondition0,
        action: FwpmAction0,
        raw_context: u64,
        reserved: *mut Guid,
        filter_id: u64,
        effective_weight: FwpValue0,
    }

    #[link(name = "fwpuclnt")]
    extern "system" {
        fn FwpmEngineOpen0(
            server_name: *const u16,
            authn_service: u32,
            auth_identity: *mut c_void,
            session: *const FwpmSession0,
            engine_handle: *mut *mut c_void,
        ) -> u32;
        fn FwpmEngineClose0(engine_handle: *mut c_void) -> u32;
        fn FwpmTransactionBegin0(engine_handle: *mut c_void, flags: u32) -> u32;
        fn FwpmTransactionCommit0(engine_handle: *mut c_void) -> u32;
        fn FwpmTransactionAbort0(engine_handle: *mut c_void) -> u32;
        fn FwpmSubLayerAdd0(
            engine_handle: *mut c_void,
            sub_layer: *const FwpmSublayer0,
            sd: *mut c_void,
        ) -> u32;
        fn FwpmFilterAdd0(
            engine_handle: *mut c_void,
            filter: *const FwpmFilter0,
            sd: *mut c_void,
            id: *mut u64,
        ) -> u32;
        fn FwpmGetAppIdFromFileName0(
            file_name: *const u16,
            app_id: *mut *mut FwpByteBlob,
        ) -> u32;
        fn FwpmFreeMemory0(p: *mut *mut c_void);
    }

    const RPC_C_AUTHN_WINNT: u32 = 10;
    const FWPM_SESSION_FLAG_DYNAMIC: u32 = 0x0000_0001;
    const FWP_ACTION_BLOCK: u32 = 0x0000_1001;
    const FWP_ACTION_PERMIT: u32 = 0x0000_1002;
    const FWP_MATCH_EQUAL: u32 = 0;

    const FWP_UINT8: u32 = 1;
    const FWP_UINT16: u32 = 2;
    const FWP_UINT64: u32 = 4;
    const FWP_BYTE_BLOB_TYPE: u32 = 12;
    const FWP_V4_ADDR_MASK: u32 = 0x100;
    const FWP_V6_ADDR_MASK: u32 = 0x101;

    const LAYER_ALE_AUTH_CONNECT_V4: Guid = Guid {
        data1: 0xc38d57d1,
        data2: 0x05a7,
        data3: 0x4c33,
        data4: [0x90, 0x4f, 0x7f, 0xbc, 0xee, 0xe6, 0x0e, 0x82],
    };
    const LAYER_ALE_AUTH_CONNECT_V6: Guid = Guid {
        data1: 0x4a72393b,
        data2: 0x319f,
        data3: 0x44bc,
        data4: [0x84, 0xc3, 0xba, 0x54, 0xdc, 0xb3, 0xb6, 0xb4],
    };
    const COND_ALE_APP_ID: Guid = Guid {
        data1: 0xd78e1e87,
        data2: 0x8644,
        data3: 0x4ea5,
        data4: [0x94, 0x37, 0xd8, 0x09, 0xec, 0xef, 0xc9, 0x71],
    };
    const COND_IP_REMOTE_ADDRESS: Guid = Guid {
        data1: 0xb235ae9a,
        data2: 0x1d64,
        data3: 0x49b8,
        data4: [0xa4, 0x4c, 0x5f, 0xf3, 0xd9, 0x09, 0x50, 0x45],
    };
    const COND_IP_LOCAL_ADDRESS: Guid = Guid {
        data1: 0xd9ee00de,
        data2: 0xc1ef,
        data3: 0x4617,
        data4: [0xbf, 0xe3, 0xff, 0xd8, 0xf5, 0xa0, 0x89, 0x57],
    };
    const COND_IP_REMOTE_PORT: Guid = Guid {
        data1: 0xc35a604d,
        data2: 0xd22b,
        data3: 0x4e1a,
        data4: [0x91, 0xb4, 0x68, 0xf6, 0x74, 0xee, 0x67, 0x4b],
    };
    const COND_IP_PROTOCOL: Guid = Guid {
        data1: 0x3971ef2b,
        data2: 0x623e,
        data3: 0x4f9a,
        data4: [0x8c, 0xb1, 0x6e, 0x79, 0xb8, 0x06, 0xb9, 0xa7],
    };
    const SUBLAYER_KEY: Guid = Guid {
        data1: 0x7e4f8c21,
        data2: 0x9b3a,
        data3: 0x4d12,
        data4: [0xa4, 0x5c, 0x18, 0x62, 0x9f, 0x33, 0x0b, 0x11],
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn zero_guid() -> Guid {
        Guid {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        }
    }

    unsafe fn add_filter(
        engine: *mut c_void,
        name: &str,
        layer: Guid,
        action_type: u32,
        weight: &mut u64,
        conditions: &mut [FwpmFilterCondition0],
    ) -> Result<(), u32> {
        let mut wname = wide(name);
        let filter = FwpmFilter0 {
            filter_key: zero_guid(),
            display_data: FwpmDisplayData0 {
                name: wname.as_mut_ptr(),
                description: ptr::null_mut(),
            },
            flags: 0,
            provider_key: ptr::null_mut(),
            provider_data: FwpByteBlob {
                size: 0,
                data: ptr::null_mut(),
            },
            layer_key: layer,
            sub_layer_key: SUBLAYER_KEY,
            weight: FwpValue0 {
                value_type: FWP_UINT64,
                value: (weight as *mut u64) as u64,
            },
            num_filter_conditions: conditions.len() as u32,
            filter_condition: if conditions.is_empty() {
                ptr::null_mut()
            } else {
                conditions.as_mut_ptr()
            },
            action: FwpmAction0 {
                action_type,
                filter_type_or_callout: zero_guid(),
            },
            raw_context: 0,
            reserved: ptr::null_mut(),
            filter_id: 0,
            effective_weight: FwpValue0 {
                value_type: 0,
                value: 0,
            },
        };
        let mut id = 0u64;
        let status = FwpmFilterAdd0(engine, &filter, ptr::null_mut(), &mut id);
        if status == 0 {
            Ok(())
        } else {
            Err(status)
        }
    }

    pub struct KillSwitch {
        engine: Option<usize>,
    }

    impl KillSwitch {
        pub fn new() -> Self {
            Self { engine: None }
        }

        pub fn is_active(&self) -> bool {
            self.engine.is_some()
        }

        pub fn disable(&mut self) {
            if let Some(raw) = self.engine.take() {
                unsafe {
                    FwpmEngineClose0(raw as *mut c_void);
                }
            }
        }

        pub fn enable(&mut self, sing_box_exe: &Path) -> Result<(), AppMessage> {
            self.disable();

            let mut session_name = wide("GEEZA Kill Switch");
            let session = FwpmSession0 {
                session_key: zero_guid(),
                display_data: FwpmDisplayData0 {
                    name: session_name.as_mut_ptr(),
                    description: ptr::null_mut(),
                },
                flags: FWPM_SESSION_FLAG_DYNAMIC,
                txn_wait_timeout_in_msec: 5000,
                process_id: 0,
                sid: ptr::null_mut(),
                username: ptr::null_mut(),
                kernel_mode: 0,
            };

            let mut engine: *mut c_void = ptr::null_mut();
            let status = unsafe {
                FwpmEngineOpen0(
                    ptr::null(),
                    RPC_C_AUTHN_WINNT,
                    ptr::null_mut(),
                    &session,
                    &mut engine,
                )
            };
            if status != 0 || engine.is_null() {
                return Err(AppMessage::new("err.killSwitchFailed")
                    .detail(format!("FwpmEngineOpen0: 0x{status:08X}")));
            }

            let res = unsafe { Self::install_filters(engine, sing_box_exe) };
            match res {
                Ok(()) => {
                    self.engine = Some(engine as usize);
                    Ok(())
                }
                Err(code) => {
                    unsafe {
                        FwpmEngineClose0(engine);
                    }
                    Err(AppMessage::new("err.killSwitchFailed")
                        .detail(format!("WFP error: 0x{code:08X}")))
                }
            }
        }

        unsafe fn install_filters(engine: *mut c_void, sing_box_exe: &Path) -> Result<(), u32> {
            let status = FwpmTransactionBegin0(engine, 0);
            if status != 0 {
                return Err(status);
            }

            let result = (|| -> Result<(), u32> {
                let mut sl_name = wide("GEEZA Kill Switch Sublayer");
                let sublayer = FwpmSublayer0 {
                    sub_layer_key: SUBLAYER_KEY,
                    display_data: FwpmDisplayData0 {
                        name: sl_name.as_mut_ptr(),
                        description: ptr::null_mut(),
                    },
                    flags: 0,
                    provider_key: ptr::null_mut(),
                    provider_data: FwpByteBlob {
                        size: 0,
                        data: ptr::null_mut(),
                    },
                    weight: 0xFFFF,
                };
                let st = FwpmSubLayerAdd0(engine, &sublayer, ptr::null_mut());
                if st != 0 {
                    return Err(st);
                }

                let mut w_block = 1u64;
                add_filter(
                    engine,
                    "GEEZA KS Block All V4",
                    LAYER_ALE_AUTH_CONNECT_V4,
                    FWP_ACTION_BLOCK,
                    &mut w_block,
                    &mut [],
                )?;
                add_filter(
                    engine,
                    "GEEZA KS Block All V6",
                    LAYER_ALE_AUTH_CONNECT_V6,
                    FWP_ACTION_BLOCK,
                    &mut w_block,
                    &mut [],
                )?;

                let mut w_allow = 10u64;
                let v4_subnets: &[(&str, u32, u32)] = &[
                    ("GEEZA KS Loopback V4", 0x7F00_0000, 0xFF00_0000),
                    ("GEEZA KS LAN 10 V4", 0x0A00_0000, 0xFF00_0000),
                    ("GEEZA KS LAN 172 V4", 0xAC10_0000, 0xFFF0_0000),
                    ("GEEZA KS LAN 192 V4", 0xC0A8_0000, 0xFFFF_0000),
                    ("GEEZA KS LinkLocal V4", 0xA9FE_0000, 0xFFFF_0000),
                ];
                for &(name, addr, mask) in v4_subnets {
                    let mut am = FwpV4AddrAndMask { addr, mask };
                    let mut cond = [FwpmFilterCondition0 {
                        field_key: COND_IP_REMOTE_ADDRESS,
                        match_type: FWP_MATCH_EQUAL,
                        condition_value: FwpValue0 {
                            value_type: FWP_V4_ADDR_MASK,
                            value: (&mut am as *mut FwpV4AddrAndMask) as u64,
                        },
                    }];
                    add_filter(
                        engine,
                        name,
                        LAYER_ALE_AUTH_CONNECT_V4,
                        FWP_ACTION_PERMIT,
                        &mut w_allow,
                        &mut cond,
                    )?;
                }

                let mut tun_am = FwpV4AddrAndMask {
                    addr: 0xAC13_0001,
                    mask: 0xFFFF_FFFF,
                };
                let mut tun_cond = [FwpmFilterCondition0 {
                    field_key: COND_IP_LOCAL_ADDRESS,
                    match_type: FWP_MATCH_EQUAL,
                    condition_value: FwpValue0 {
                        value_type: FWP_V4_ADDR_MASK,
                        value: (&mut tun_am as *mut FwpV4AddrAndMask) as u64,
                    },
                }];
                add_filter(
                    engine,
                    "GEEZA KS Tunnel V4",
                    LAYER_ALE_AUTH_CONNECT_V4,
                    FWP_ACTION_PERMIT,
                    &mut w_allow,
                    &mut tun_cond,
                )?;

                let mut loop_v6 = FwpV6AddrAndMask {
                    addr: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
                    prefix_length: 128,
                };
                let mut loop_v6_cond = [FwpmFilterCondition0 {
                    field_key: COND_IP_REMOTE_ADDRESS,
                    match_type: FWP_MATCH_EQUAL,
                    condition_value: FwpValue0 {
                        value_type: FWP_V6_ADDR_MASK,
                        value: (&mut loop_v6 as *mut FwpV6AddrAndMask) as u64,
                    },
                }];
                add_filter(
                    engine,
                    "GEEZA KS Loopback V6",
                    LAYER_ALE_AUTH_CONNECT_V6,
                    FWP_ACTION_PERMIT,
                    &mut w_allow,
                    &mut loop_v6_cond,
                )?;

                let mut dhcp_cond = [
                    FwpmFilterCondition0 {
                        field_key: COND_IP_PROTOCOL,
                        match_type: FWP_MATCH_EQUAL,
                        condition_value: FwpValue0 {
                            value_type: FWP_UINT8,
                            value: 17,
                        },
                    },
                    FwpmFilterCondition0 {
                        field_key: COND_IP_REMOTE_PORT,
                        match_type: FWP_MATCH_EQUAL,
                        condition_value: FwpValue0 {
                            value_type: FWP_UINT16,
                            value: 67,
                        },
                    },
                ];
                add_filter(
                    engine,
                    "GEEZA KS DHCP V4",
                    LAYER_ALE_AUTH_CONNECT_V4,
                    FWP_ACTION_PERMIT,
                    &mut w_allow,
                    &mut dhcp_cond,
                )?;

                let exe_wide: Vec<u16> = sing_box_exe
                    .as_os_str()
                    .encode_wide()
                    .chain(Some(0))
                    .collect();
                let mut app_id_blob: *mut FwpByteBlob = ptr::null_mut();
                let app_st = FwpmGetAppIdFromFileName0(exe_wide.as_ptr(), &mut app_id_blob);
                if app_st == 0 && !app_id_blob.is_null() {
                    let mut w_app = 15u64;
                    let mut cond_v4 = [FwpmFilterCondition0 {
                        field_key: COND_ALE_APP_ID,
                        match_type: FWP_MATCH_EQUAL,
                        condition_value: FwpValue0 {
                            value_type: FWP_BYTE_BLOB_TYPE,
                            value: app_id_blob as u64,
                        },
                    }];
                    let r4 = add_filter(
                        engine,
                        "GEEZA KS Permit sing-box V4",
                        LAYER_ALE_AUTH_CONNECT_V4,
                        FWP_ACTION_PERMIT,
                        &mut w_app,
                        &mut cond_v4,
                    );
                    let mut cond_v6 = [FwpmFilterCondition0 {
                        field_key: COND_ALE_APP_ID,
                        match_type: FWP_MATCH_EQUAL,
                        condition_value: FwpValue0 {
                            value_type: FWP_BYTE_BLOB_TYPE,
                            value: app_id_blob as u64,
                        },
                    }];
                    let r6 = add_filter(
                        engine,
                        "GEEZA KS Permit sing-box V6",
                        LAYER_ALE_AUTH_CONNECT_V6,
                        FWP_ACTION_PERMIT,
                        &mut w_app,
                        &mut cond_v6,
                    );
                    FwpmFreeMemory0(&mut app_id_blob as *mut *mut FwpByteBlob as *mut *mut c_void);
                    r4?;
                    r6?;
                } else {
                    return Err(if app_st != 0 { app_st } else { 1 });
                }

                Ok(())
            })();

            if result.is_ok() {
                let commit_st = FwpmTransactionCommit0(engine);
                if commit_st != 0 {
                    let _ = FwpmTransactionAbort0(engine);
                    return Err(commit_st);
                }
                Ok(())
            } else {
                let _ = FwpmTransactionAbort0(engine);
                result
            }
        }
    }

    impl Drop for KillSwitch {
        fn drop(&mut self) {
            self.disable();
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::i18n::AppMessage;
    use std::path::Path;

    pub struct KillSwitch;
    impl KillSwitch {
        pub fn new() -> Self {
            Self
        }
        pub fn is_active(&self) -> bool {
            false
        }
        pub fn enable(&mut self, _sing_box_exe: &Path) -> Result<(), AppMessage> {
            Err(AppMessage::new("err.windowsOnly"))
        }
        pub fn disable(&mut self) {}
    }
}

pub use imp::KillSwitch;
