#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlogPost {
    pub id: i32,
    pub title: &'static str,
    pub date: &'static str,
    pub html: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Project {
    pub slug: &'static str,
    pub title: &'static str,
    pub link: Option<&'static str>,
    pub order: i32,
    pub description: &'static str,
    pub html: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/generated_content.rs"));

pub fn all_posts() -> &'static [BlogPost] {
    POSTS
}

pub fn get_post(id: i32) -> Option<BlogPost> {
    POSTS.iter().copied().find(|p| p.id == id)
}

pub fn all_projects() -> &'static [Project] {
    PROJECTS
}

pub fn get_project(slug: &str) -> Option<Project> {
    PROJECTS.iter().copied().find(|p| p.slug == slug)
}
