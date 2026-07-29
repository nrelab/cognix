#[allow(deprecated)]
use cocoa::base::id;
use cognixui::platform::mac::make_nsstring;

use crate::channel::ChannelState;

unsafe extern "C" {
    /// ObjC function to create and register the NSServices provider for the
    /// application.
    fn cognix_register_services_provider();
}

/// Initializes application services.
pub fn init() {
    unsafe {
        cognix_register_services_provider();
    }
}

/// Returns an NSString containing the custom URL scheme that this build of the
/// application will respond to.
///
/// Called synchronously from the NSServices dispatch path in
/// `services.m::forFilesFromPasteboard:performAction:`, which wraps the body in
/// an `@autoreleasepool` block. That ambient pool owns the returned NSString.
#[allow(deprecated)]
#[unsafe(no_mangle)]
extern "C-unwind" fn cognix_services_provider_custom_url_scheme() -> id {
    make_nsstring(ChannelState::url_scheme())
}
