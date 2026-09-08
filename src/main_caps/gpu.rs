//! Explicit GPU grants are independent of full-access and script authority headers.
use crate::capability::Authority;
use std::{cell::Cell, rc::Rc};

thread_local! { static DEVICE: Cell<Option<usize>> = const { Cell::new(None) }; }

pub(crate) fn parse(args: &[String], position: &mut usize) {
    *position += 1;
    let result = args
        .get(*position)
        .ok_or("--grant-gpu requires a non-negative hardware device index")
        .and_then(|value| {
            value
                .parse::<usize>()
                .map_err(|_| "--grant-gpu requires a non-negative hardware device index")
        });
    let device = result.unwrap_or_else(|error| fail(error));
    if !cfg!(feature = "gpu-vulkan") {
        fail("--grant-gpu requires a build with --features gpu-vulkan");
    }
    DEVICE.with(|slot| {
        if slot.get().is_some() {
            fail("--grant-gpu may be supplied only once");
        }
        slot.set(Some(device));
    });
    *position += 1;
}

fn fail(message: &str) -> ! {
    eprintln!("tetherscript: {message}");
    std::process::exit(2)
}

pub(crate) fn authority() -> Option<Rc<dyn Authority>> {
    #[cfg(feature = "gpu-vulkan")]
    {
        DEVICE.with(|slot| {
            slot.get()
                .map(|index| Rc::new(crate::gpu::GpuAuthority::new(index)) as Rc<dyn Authority>)
        })
    }
    #[cfg(not(feature = "gpu-vulkan"))]
    {
        None
    }
}

// The CLI executes one command per process. The capability object installed
// in each new runtime carries the selected device and supports normal revoke/
// narrowing; neither full-access nor a script comment populates this cell.
