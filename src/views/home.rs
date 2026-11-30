use crate::Route;
use dioxus::prelude::*;

use crate::views::content;

#[component]
pub fn Home() -> Element {
    let posts = content::all_posts();

    rsx! {
        div { class: "home-intro",
            p { class: "tagline", "Welcome" }
            h1 { "About me" }
            p {
                "I'm a product oriented developer and builder based in Los Angeles. I've worked on "
                "mobile, fullstack and backend development. Lately, I've been learning embedded "
                "engineering with Rust."
            }
            p { class: "muted", "This blog is where I share my projects and talk about what I'm up to." }

            section { class: "recent-posts",
                h2 { "Recent" }
                div { class: "recent-posts-stack",
                    {posts.iter().rev().map(|post| {
                        rsx! {
                            Link {
                                key: "{post.id}",
                                class: "post-bar",
                                to: Route::Blog { id: post.id },
                                span { class: "post-bar-date", "{post.date}" }
                                span { class: "post-bar-title", "{post.title}" }
                            }
                        }
                    })}
                }
            }
        }
    }
}
