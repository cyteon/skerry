use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use spin::Mutex;

mod initrd;

pub enum Kind {
    File(Vec<u8>),
    Dir(BTreeMap<String, usize>),
}

pub struct Inode {
    pub kind: Kind,
    pub parent: usize,
}

pub struct RamFs {
    nodes: Vec<Option<Inode>>,
}

#[derive(Debug)]
pub enum FsError {
    InvalidName,
    NotFound,
    NotADirectory,
    NotAFile,
    AlreadyExists,
}

pub enum OpenMode {
    None,
    Create,
    Truncate,
    Append,
}

pub static FS: Mutex<RamFs> = Mutex::new(RamFs { nodes: Vec::new() });

impl RamFs {
    pub fn init(&mut self) {
        let root = Inode {
            kind: Kind::Dir(BTreeMap::new()),
            parent: 0,
        };

        self.nodes.push(Some(root));
    }

    pub fn lookup(&self, path: &str) -> Result<usize, FsError> {
        let mut current = 0;

        for part in path.split('/').filter(|p| !p.is_empty() && *p != ".") {
            current = match &self.node(current)?.kind {
                Kind::Dir(entries) => entries.get(part).copied().ok_or(FsError::NotFound)?,
                Kind::File(_) => return Err(FsError::NotADirectory),
            };
        }

        Ok(current)
    }

    pub fn data(&self, ino: usize) -> Result<&[u8], FsError> {
        match &self.node(ino)?.kind {
            Kind::File(data) => Ok(data),
            Kind::Dir(_) => Err(FsError::NotAFile),
        }
    }

    pub fn create_dir(&mut self, parent: usize, name: &str) -> Result<usize, FsError> {
        self.create(parent, name, Kind::Dir(BTreeMap::new()))
    }

    pub fn create_file(
        &mut self,
        parent: usize,
        name: &str,
        data: Vec<u8>,
    ) -> Result<usize, FsError> {
        self.create(parent, name, Kind::File(data))
    }

    fn create(&mut self, parent: usize, name: &str, kind: Kind) -> Result<usize, FsError> {
        if name.is_empty() {
            return Err(FsError::InvalidName);
        }

        match &self.node(parent)?.kind {
            Kind::Dir(entries) => {
                if entries.contains_key(name) {
                    return Err(FsError::AlreadyExists);
                }
            }
            Kind::File(_) => return Err(FsError::NotADirectory),
        }

        let ino = self.alloc_node(Inode { kind: kind, parent });

        if let Kind::Dir(entries) = &mut self.node_mut(parent)?.kind {
            entries.insert(name.to_string(), ino);
        }

        Ok(ino)
    }

    pub fn create_path(&mut self, path: &str) -> Result<usize, FsError> {
        let mut current = 0;

        for part in path.split('/').filter(|p| !p.is_empty() && *p != ".") {
            let existing = match &self.node(current)?.kind {
                Kind::Dir(entries) => entries.get(part).copied(),
                Kind::File(_) => return Err(FsError::NotADirectory),
            };

            current = match existing {
                Some(ino) => ino,
                None => self.create_dir(current, part)?,
            };
        }

        Ok(current)
    }

    fn alloc_node(&mut self, inode: Inode) -> usize {
        let ino = self.nodes.len();
        self.nodes.push(Some(inode));

        ino
    }

    pub fn truncate(&mut self, ino: usize) -> Result<(), FsError> {
        let inode = self.node_mut(ino)?;

        match &mut inode.kind {
            Kind::File(data) => {
                data.clear();
                Ok(())
            }
            Kind::Dir(_) => Err(FsError::NotAFile),
        }
    }

    pub fn node(&self, ino: usize) -> Result<&Inode, FsError> {
        self.nodes
            .get(ino)
            .and_then(|node| node.as_ref())
            .ok_or(FsError::NotFound)
    }

    pub fn create_file_path(&mut self, path: &str) -> Result<usize, FsError> {
        let parts = path
            .split('/')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();

        let parent_path = format!("/{}", parts[..parts.len() - 1].join("/"));
        let parent_ino = match self.lookup(&parent_path) {
            Ok(ino) => ino,
            Err(_) => return Err(FsError::NotFound),
        };

        self.create_file(parent_ino, parts[parts.len() - 1], Vec::new())
    }

    fn node_mut(&mut self, ino: usize) -> Result<&mut Inode, FsError> {
        self.nodes
            .get_mut(ino)
            .and_then(|node| node.as_mut())
            .ok_or(FsError::NotFound)
    }
}

pub fn init() {
    FS.lock().init();
    initrd::unpack();

    crate::info!("ramfs initialized");
}

pub fn resolve(cwd: &str, path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let base = if path.starts_with('/') { "" } else { cwd };

    for part in base.split("/").chain(path.split("/")) {
        match part {
            "" | "." => {}

            ".." => {
                parts.pop();
            }

            _ => {
                parts.push(part);
            }
        }
    }

    let mut out = String::from("/");
    out.push_str(&parts.join("/"));
    out
}
