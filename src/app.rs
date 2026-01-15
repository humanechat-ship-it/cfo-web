use leptos::*;
use leptos::prelude::*;
use leptos::logging::log;
use web_sys::{HtmlInputElement, FormData, RequestInit, Response};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures;
use std::rc::Rc;
use std::cell::RefCell;
use leptos_router::components::{Router, Routes, Route, A};
use leptos_router::path;

// 1. Declare the JavaScript bridge function
#[wasm_bindgen]
extern "C" {
    fn convertLocallyWithZeta(file: web_sys::File, target: String);
}

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <main>
                <Routes fallback=|| view! { 
                    <div class="p-10 text-center text-red-400">
                        <h1>"404 Not Found"</h1>
                        <A href="/">"Go home"</A>
                    </div>
                }>
                    <Route path=path!("/") view=|| view! { <Home/> }/>
                </Routes>
            </main>
        </Router>
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="stylesheet" href="/pkg/cfilesdemo.css"/>
                
                //<!-- ZetaJS CDN and Bridge -->
                <script src="https://cdn.zetaoffice.net/zetaoffice_latest/zeta.js"></script>
                <script type="module" src="/assets/office_bridge.js"></script>

                <script type="module">
                    "import init, { hydrate } from '/pkg/cfilesdemo.js';
                    init('/pkg/cfilesdemo.wasm').then(hydrate);"
                </script>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[derive(Clone, PartialEq)]
pub struct SerializableFile {
    #[cfg(feature = "hydrate")]
    pub file: web_sys::File,
}

impl SerializableFile {
    pub fn name(&self) -> String {
        #[cfg(feature = "hydrate")]
        { self.file.name() }
        #[cfg(not(feature = "hydrate"))]
        { String::new() }
    }
}

unsafe impl Send for SerializableFile {}
unsafe impl Sync for SerializableFile {}

#[component]
fn Home() -> impl IntoView {
    let selected_file = create_rw_signal(None::<SerializableFile>);
    let (target_format, set_target_format) = create_signal("PDF".to_string());
    let (prompt_text, set_prompt_text) = create_signal("".to_string());
    
    let formats = vec!["pdf", "txt", "docx", "mp3", "wav", "flac", "avi", "mp4", "mkv", "mov", "rtf", "odt", "epub", "pptx", "mediawiki", "asciidoc", "json"];

    let handle_convert = move |_| {
        log!("Button clicked");
        if let Some(s_file) = selected_file.get() {
            let target_ext = target_format.get().to_lowercase();
            let original_name = s_file.name();
            
            // Determine if we use local ZetaJS or Server-side
            let heavy_formats = ["docx", "doc", "xls", "xlsx", "ppt", "ods", "pptx", "odt", "csv", "odp", "rtf", "html"]; 
            let is_heavy = heavy_formats.iter().any(|&f| original_name.to_lowercase().ends_with(f));

            #[cfg(feature = "hydrate")] 
            {
                if is_heavy {
                    log!("Initiating LOCAL conversion via ZetaJS: {:?}", original_name);
                    convertLocallyWithZeta(s_file.file.clone(), target_ext);
                } else {
                    log!("Initiating SERVER conversion via API: {:?}", original_name);
                    
                    let form_data = FormData::new().unwrap();
                    form_data.append_with_blob("file", &s_file.file).unwrap();
                    form_data.append_with_str("target", &target_ext).unwrap(); 
                    form_data.append_with_str("prompt", &prompt_text.get()).unwrap();

                    let mut opts = RequestInit::new();
                    opts.set_method("POST");
                    opts.set_body(form_data.as_ref());

                    let stem = original_name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&original_name).to_string();
                    let download_name = format!("{}.{}", stem, target_ext);
                    let request_promise = window().fetch_with_str_and_init("/api/convert", &opts);

                    wasm_bindgen_futures::spawn_local(async move { 
                        if let Ok(resp_value) = wasm_bindgen_futures::JsFuture::from(request_promise).await {
                            let resp: Response = resp_value.dyn_into().unwrap();
                            if resp.ok() {
                                let blob_promise = resp.blob().unwrap();
                                if let Ok(blob_value) = wasm_bindgen_futures::JsFuture::from(blob_promise).await {
                                    let blob: web_sys::Blob = blob_value.dyn_into().unwrap();
                                    let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();
                                    let a = document().create_element("a").unwrap().dyn_into::<web_sys::HtmlAnchorElement>().unwrap();
                                    a.set_href(&url);  
                                    a.set_download(&download_name);
                                    a.click(); 
                                    web_sys::Url::revoke_object_url(&url).unwrap();
                                }
                            }
                        }
                    });
                }
            }
        } else {
            log!("No file selected");
        }
    };

    view! {
        <main style="display: flex; flex-direction: column; align-items: center; padding: 50px; font-family: sans-serif;">
            <h1 style="margin-bottom: 40px;">"Convert your files"</h1>

            <div style="display: flex; gap: 30px; margin-bottom: 40px; width: 100%; max-width: 900px; height: 300px;">
                <div style="flex: 1; border: 2px dashed #555; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; border-radius: 15px;">
                    <p>{move || selected_file.get().map(|f| f.name()).unwrap_or("No file chosen".to_string())}</p>
                    <label style="background: #444; color: #fff; padding: 10px 20px; border-radius: 5px; cursor: pointer;">
                        "Upload file"
                        <input type="file" style="display: none;" on:change=move |ev| {
                            let files = event_target::<HtmlInputElement>(&ev).files().unwrap();
                            if let Some(file) = files.get(0) {
                                #[cfg(feature = "hydrate")]
                                selected_file.set(Some(SerializableFile { file }));
                            }
                        } />
                    </label>
                </div>

                <div style="flex: 1; border: 1px solid #444; padding: 30px; display: flex; flex-direction: column; justify-content: space-between; border-radius: 15px;">
                   <div> 
                        <input type="text" placeholder="Prompt text (optional)" 
                            style="width: 100%; padding: 10px; margin-bottom: 10px;"
                            on:input=move |ev| set_prompt_text.set(event_target_value(&ev)) />
                        <select style="width: 100%; padding: 10px;" on:change=move |ev| set_target_format.set(event_target_value(&ev))>
                            {formats.into_iter().map(|f| view! { <option value=f.to_string()>{f.to_uppercase()}</option> }).collect::<Vec<_>>()}
                        </select> 
                   </div>
                    <button on:click=handle_convert style="width: 100%; padding: 15px; background: #28a745; color: #fff; border: none; border-radius: 5px; cursor: pointer;">"Convert"</button>
                </div>
            </div>

            <div style="width: 60%; max-width: 540px; border: 1px solid #444; padding: 30px; border-radius: 15px;">
                <h3 style="margin-top: 0;">"Why use our app -"</h3>
                <ul style="line-height: 1.6;">
                    <li>"Files are processed locally via ZetaJS when possible"</li>
                    <li>"No sensitive documents ever leave your browser"</li>
                    <li>"Fast, private, and secure format conversion"</li>
                </ul>
            </div>
        </main>
    }
}