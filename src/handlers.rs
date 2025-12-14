use memmap2::MmapMut;
use std::fs::File;
use std::os::fd::AsFd;
use wayland_client::{Connection, QueueHandle, protocol::*};
use wayland_client::{Dispatch, delegate_noop};
use wayland_client::{Proxy, WEnum};
use wayland_protocols::xdg::shell::client::*;

use crate::{HEIGHT, State, WIDTH, draw};

fn create_shm_buffer(w: usize, h: usize) -> (File, MmapMut) {
    let size = w.checked_mul(h).unwrap().checked_mul(4).unwrap();
    let file = tempfile::tempfile().expect("tempfile");
    file.set_len(size as u64).expect("set_len");

    let mmap = unsafe { memmap2::MmapMut::map_mut(&file).expect("No file..?") };

    (file, mmap)
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &wl_registry::WlRegistry,
        event: <wl_registry::WlRegistry as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        qhandle: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match &interface[..] {
                "wl_compositor" => {
                    println!("Found {interface} ({version})");
                    let compositor =
                        proxy.bind::<wl_compositor::WlCompositor, _, _>(name, 6, qhandle, ());
                    let surface = compositor.create_surface(qhandle, ());
                    println!("Found wl_surface {}", surface.version());
                    state.base_surface = Some(surface);

                    if state.wm_base.is_some() && state.xdg_surface.is_none() {
                        state.init_xdg_surface(qhandle);
                    }
                }
                "wl_shm" => {
                    println!("Found {interface} ({version})");
                    let shm = proxy.bind::<wl_shm::WlShm, _, _>(name, 1, qhandle, ());

                    let (file, mmap) = create_shm_buffer(WIDTH, HEIGHT);

                    state.shm_file = Some(file);
                    state.mmap = Some(mmap);

                    let size = (WIDTH * HEIGHT * 4) as i32;
                    let pool = shm.create_pool(
                        state.shm_file.as_ref().unwrap().as_fd(),
                        size,
                        qhandle,
                        (),
                    );
                    let buffer = pool.create_buffer(
                        0,
                        WIDTH as i32,
                        HEIGHT as i32,
                        (WIDTH * 4) as i32,
                        wl_shm::Format::Argb8888,
                        qhandle,
                        (),
                    );
                    state.buffer = Some(buffer.clone());
                    if state.configured {
                        let surface = state.base_surface.as_ref().unwrap();
                        surface.attach(Some(&buffer), 0, 0);
                        surface.commit();
                        if state.frame_callback.is_none() {
                            state.frame_callback = Some(surface.frame(qhandle, ()));
                        }
                    }
                }
                "wl_seat" => {
                    println!("Found {interface} ({version})");
                    proxy.bind::<wl_seat::WlSeat, _, _>(name, 1, qhandle, ());
                }
                "xdg_wm_base" => {
                    println!("Found {interface} ({version})");
                    let wm_base = proxy.bind::<xdg_wm_base::XdgWmBase, _, _>(name, 1, qhandle, ());
                    state.wm_base = Some(wm_base);

                    if state.base_surface.is_some() && state.xdg_surface.is_none() {
                        state.init_xdg_surface(qhandle);
                    }
                }
                _ => {}
            }
        }
    }
}

delegate_noop!(State: ignore wl_compositor::WlCompositor);
delegate_noop!(State: ignore wl_surface::WlSurface);
delegate_noop!(State: ignore wl_shm::WlShm);
delegate_noop!(State: ignore wl_shm_pool::WlShmPool);
delegate_noop!(State: ignore wl_buffer::WlBuffer);

impl Dispatch<wl_callback::WlCallback, ()> for State {
    fn event(
        state: &mut Self,
        _: &wl_callback::WlCallback,
        event: <wl_callback::WlCallback as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        qhandle: &QueueHandle<Self>,
    ) {
        if let wl_callback::Event::Done {
            callback_data: time,
        } = event
        {
            let surface = state.base_surface.as_ref().unwrap();
            state.frame_callback = Some(surface.frame(qhandle, ()));
            draw(state, time);

            let mmap = state.mmap.as_mut().unwrap();
            unsafe { state.screen.copy(mmap.as_mut_ptr() as *mut u32) };

            let surface = state.base_surface.as_ref().unwrap();
            let buffer = state.buffer.as_ref().unwrap();
            surface.attach(Some(buffer), 0, 0);
            surface.damage_buffer(0, 0, i32::MAX, i32::MAX);
            surface.commit();

            state.last_frame = time;
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &xdg_surface::XdgSurface,
        event: <xdg_surface::XdgSurface as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        qhandle: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            proxy.ack_configure(serial);
            state.configured = true;
            let surface = state.base_surface.as_ref().unwrap();
            if let Some(ref buffer) = state.buffer {
                surface.attach(Some(buffer), 0, 0);
                surface.commit();
                if state.frame_callback.is_none() {
                    state.frame_callback = Some(surface.frame(qhandle, ()));
                }
            }
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for State {
    fn event(
        state: &mut Self,
        _: &xdg_toplevel::XdgToplevel,
        event: <xdg_toplevel::XdgToplevel as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_toplevel::Event::Close = event {
            state.running = false;
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        proxy: &wl_seat::WlSeat,
        event: <wl_seat::WlSeat as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        qhandle: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(capabilities),
        } = event
            && capabilities.contains(wl_seat::Capability::Keyboard)
        {
            proxy.get_keyboard(qhandle, ());
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for State {
    fn event(
        _: &mut Self,
        proxy: &xdg_wm_base::XdgWmBase,
        event: <xdg_wm_base::XdgWmBase as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            proxy.pong(serial);
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for State {
    fn event(
        state: &mut Self,
        _: &wl_keyboard::WlKeyboard,
        event: <wl_keyboard::WlKeyboard as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Key { key, .. } = event
            && key == 1
        {
            state.running = false;
        }
    }
}
