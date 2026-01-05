use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
use leptos::task::*;
use serde::{Deserialize, Serialize};

use crate::store_trait::*;

// use anyhow::{Result, Ok, Error};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}



#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/todo.css"/>

        // sets the document title
        <Title text="Welcome to Leptos"/>
        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("") view=HomePage/>
                </Routes>
            </main>
        </Router>
    }
}


type ItemId = i32;

#[derive(Debug, Deserialize, Serialize, Clone)]
struct AppState{
    item_id: ItemId,
}

impl StoredState for AppState {
    const FILE_PATH: &'static str = "./app_state.json";
    fn initial_value() -> Self {
        Self { item_id: 0 }
    }
}

#[derive(Hash, Eq, PartialEq, Debug, Serialize, Deserialize, Clone)]
struct Item {
    title: String,
    details: String,
    id: ItemId,
    finished: bool,
    tags: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct TodoStore {
    items: Vec<Item>,
}

impl StoredState for TodoStore {
    const FILE_PATH: &'static str = "./todo_store.json";
    fn initial_value() -> Self {
        Self { items: Vec::new() }
    }
}


fn get_new_id() -> ItemId {
    let mut id: ItemId = 0;
    AppState::update(|state| {
        state.item_id += 1;
        id = state.item_id;
    });
    return id;
}

#[server]
async fn create_collection() -> Result<ItemId, ServerFnError> {
    let id = get_new_id();
    Ok(id)
}

// creates an item and 
#[server]
async fn create_item(title: String) -> Result<Item, ServerFnError> {
    let id = get_new_id();
    let item = Item {
        title: title,
        details: "".to_string(),
        id: id,
        finished: false,
        tags: Vec::new(),
    };
    TodoStore::update(|store| {
        store.items.push(item.clone());
    });
    Ok(item)
}

#[server]
async fn get_items() -> Result<Vec<Item>, ServerFnError> {
    Ok(TodoStore::get().items)
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    // Creates a reactive value to update the button
    let items = RwSignal::new(Vec::<Item>::new());
    let wip_string = RwSignal::new("".to_string());
    spawn(async move {
        items.set(get_items().await.unwrap())
    });

    view! {
        <h1>"Todo List"</h1>
        <For
            each = move || items.get()
            key = |item| item.clone()
            children = move |item| view! {
                <div>{item.title} {item.id}</div>
            }
        />
        // <div>{wip_string}</div>
        <input type="text" bind:value={wip_string}/>
        <button on:click = move |_| {
            spawn_local(async move {
                items.write().push(create_item(wip_string.get_untracked()).await.unwrap_or_else(|_|{panic!("adsfasdfa")}));
                //                 Item {
                //     title: wip_string.get_untracked(),
                //     details: "String".to_string(),
                //     id: create_item().await.unwrap_or_else(|_| panic!("create_item failed")),
                //     finished: false,
                //     tags: vec!["aaa".to_string()],
                // });
                wip_string.set("".to_string());
            });
        }>"Add Item"</button>
    }
}
