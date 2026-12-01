//! Unicode text clipboard shared with the UI. No automatic local clipboard reads.
use ironrdp_cliprdr::{
    backend::{ClipboardMessage, CliprdrBackend},
    pdu::*,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
use zeroize::Zeroizing;

const MAX_TEXT: usize = 1024 * 1024;
#[derive(Default)]
struct State {
    local: Zeroizing<String>,
    queued: Option<Zeroizing<String>>,
    remote: Option<String>,
    messages: VecDeque<ClipboardMessage>,
    ready: bool,
    awaiting: bool,
    paste: bool,
    failed: bool,
}
#[derive(Clone, Default)]
pub struct Bridge(Arc<Mutex<State>>);
impl std::fmt::Debug for Bridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TextClipboard [redacted]")
    }
}
impl Bridge {
    pub fn backend(&self) -> impl CliprdrBackend + use<> {
        Backend(self.clone())
    }
    pub fn publish(&self, text: String) -> bool {
        if text.len() > MAX_TEXT || text.contains('\0') {
            return false;
        }
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if !state.ready {
            return false;
        }
        if state.awaiting {
            state.queued = Some(Zeroizing::new(text));
        } else {
            offer(&mut state, Zeroizing::new(text));
        }
        true
    }
    pub fn take_remote(&self) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remote
            .take()
    }
    pub fn take_paste(&self) -> bool {
        std::mem::take(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()).paste)
    }
    pub fn failed(&self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).failed
    }
    pub fn clear(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = State::default();
    }
    pub fn flush(&self, sender: &tokio::sync::mpsc::Sender<ironrdp_client::rdp::RdpInputEvent>) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        while let Some(message) = state.messages.pop_front() {
            if let Err(error) =
                sender.try_send(ironrdp_client::rdp::RdpInputEvent::Clipboard(message))
            {
                if let ironrdp_client::rdp::RdpInputEvent::Clipboard(message) = error.into_inner() {
                    state.messages.push_front(message);
                }
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_exchange_waits_for_ack_and_serves_unicode() {
        let bridge = Bridge::default();
        let mut backend = bridge.backend();
        assert!(!bridge.publish("before handshake".into()));
        backend.on_ready();
        assert!(bridge.publish("été 日本語".into()));
        assert!(!bridge.take_paste());
        backend.on_format_list_response(true);
        assert!(bridge.take_paste());
        backend.on_format_data_request(FormatDataRequest {
            format: ClipboardFormatId::CF_UNICODETEXT,
        });
        let mut state = bridge.0.lock().expect("clipboard lock");
        let ClipboardMessage::SendFormatData(data) =
            state.messages.pop_back().expect("clipboard response")
        else {
            panic!("expected data")
        };
        assert_eq!(
            data.to_unicode_string().expect("Unicode text"),
            "été 日本語"
        );
    }
    #[test]
    fn remote_text_and_limits_and_clear() {
        let bridge = Bridge::default();
        let mut backend = bridge.backend();
        backend.on_ready();
        backend.on_format_data_response(FormatDataResponse::new_unicode_string("remote text"));
        assert_eq!(bridge.take_remote().as_deref(), Some("remote text"));
        assert!(!bridge.publish("x".repeat(MAX_TEXT + 1)));
        assert!(!bridge.publish("bad\0text".into()));
        assert!(bridge.publish("private".into()));
        assert!(!format!("{bridge:?}").contains("private"));
        bridge.clear();
        assert!(bridge.0.lock().expect("clipboard lock").local.is_empty());
        assert!(!bridge.take_paste());
    }
}
fn enqueue(state: &mut State, message: ClipboardMessage) {
    if state.messages.len() >= 32 {
        state.failed = true;
        return;
    }
    state.messages.push_back(message);
}
fn offer(state: &mut State, text: Zeroizing<String>) {
    state.local = text;
    state.awaiting = true;
    enqueue(
        state,
        ClipboardMessage::SendInitiateCopy(vec![ClipboardFormat::new(
            ClipboardFormatId::CF_UNICODETEXT,
        )]),
    );
}
#[derive(Debug)]
struct Backend(Bridge);
ironrdp_core::impl_as_any!(Backend);
impl CliprdrBackend for Backend {
    fn temporary_directory(&self) -> &str {
        ""
    }
    fn client_capabilities(&self) -> ClipboardGeneralCapabilityFlags {
        ClipboardGeneralCapabilityFlags::USE_LONG_FORMAT_NAMES
    }
    fn on_ready(&mut self) {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner()).ready = true;
    }
    fn on_request_format_list(&mut self) {
        enqueue(
            &mut self.0.0.lock().unwrap_or_else(|e| e.into_inner()),
            ClipboardMessage::SendInitiateCopy(vec![]),
        );
    }
    fn on_process_negotiated_capabilities(&mut self, _: ClipboardGeneralCapabilityFlags) {}
    fn on_remote_copy(&mut self, formats: &[ClipboardFormat]) {
        if formats
            .iter()
            .any(|format| format.id() == ClipboardFormatId::CF_UNICODETEXT)
        {
            enqueue(
                &mut self.0.0.lock().unwrap_or_else(|e| e.into_inner()),
                ClipboardMessage::SendInitiatePaste(ClipboardFormatId::CF_UNICODETEXT),
            );
        }
    }
    fn on_format_list_response(&mut self, ok: bool) {
        let mut state = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
        if !state.awaiting {
            return;
        }
        state.awaiting = false;
        if let Some(text) = state.queued.take() {
            offer(&mut state, text);
        } else {
            state.paste = ok;
            state.failed |= !ok;
        }
    }
    fn on_format_data_request(&mut self, request: FormatDataRequest) {
        let mut state = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
        let data = if request.format == ClipboardFormatId::CF_UNICODETEXT {
            FormatDataResponse::new_unicode_string(&state.local)
        } else {
            FormatDataResponse::new_error()
        };
        enqueue(&mut state, ClipboardMessage::SendFormatData(data));
    }
    fn on_format_data_response(&mut self, response: FormatDataResponse<'_>) {
        if !response.is_error()
            && response.data().len() <= MAX_TEXT * 2 + 2
            && let Ok(text) = response.to_unicode_string()
            && text.len() <= MAX_TEXT
        {
            self.0.0.lock().unwrap_or_else(|e| e.into_inner()).remote = Some(text);
        }
    }
    fn on_file_contents_request(&mut self, _: FileContentsRequest) {}
    fn on_file_contents_response(&mut self, _: FileContentsResponse<'_>) {}
    fn on_lock(&mut self, _: LockDataId) {}
    fn on_unlock(&mut self, _: LockDataId) {}
}
