use super::*;

fn now<F: std::future::Future>(future: F) -> F::Output {
    ready(future).unwrap()
}

#[test]
fn names_that_could_leave_the_folder_are_refused() {
    for bad in [
        "", "/a", "a/", "a//b", ".", "..", "a/../b", "a\\b", "a\nb", "%2e%2e/a", "a/%2F/b", "%252e%252e", "a%00",
    ] {
        assert_eq!(path::file(bad), Err(Error::BadName), "{bad:?}");
    }
    for good in ["a", "a b/ü.json", "50% done.txt", ".hidden", "a..b"] {
        assert_eq!(path::file(good), Ok(good));
    }
    assert!(path::file(&"a".repeat(path::MAX_PATH + 1)).is_err());
    assert!(!path::contains("songs", "songs/a"));
}

/// The steps every backend must take the same way.
fn same_everywhere(files: &impl Files) {
    assert_eq!(now(files.list("")).unwrap(), []);
    assert_eq!(now(files.list("missing")).unwrap(), []);
    now(files.write("songs/a.json", b"one")).unwrap();
    now(files.write("songs/a.json", b"two")).unwrap();
    now(files.write("b.txt", b"")).unwrap();
    assert_eq!(now(files.read("songs/a.json", 3)).unwrap(), b"two");
    assert_eq!(now(files.read("songs/a.json", 2)), Err(Error::TooLarge));
    assert_eq!(now(files.read("songs/none", 9)), Err(Error::NotFound));
    let top = now(files.list("")).unwrap();
    let seen: Vec<_> = top.iter().map(|e| (e.name.as_str(), e.folder, e.size)).collect();
    assert_eq!(seen, [("b.txt", false, 0), ("songs", true, 0)]);
    let songs = now(files.list("songs/")).unwrap();
    assert_eq!((songs.len(), songs[0].name.as_str(), songs[0].size), (1, "a.json", 3));
    assert!(songs[0].modified.is_some());

    assert_eq!(now(files.rename("songs/a.json", "b.txt")), Err(Error::Exists));
    assert_eq!(now(files.rename("none", "c")), Err(Error::NotFound));
    now(files.rename("songs/a.json", "old/a b+c%.json")).unwrap();
    assert_eq!(now(files.read("old/a b+c%.json", 9)).unwrap(), b"two");
    assert_eq!(now(files.read("songs/a.json", 9)), Err(Error::NotFound));
    now(files.delete("old/a b+c%.json")).unwrap();
    assert_eq!(now(files.delete("old/a b+c%.json")), Err(Error::NotFound));

    for bad in ["../b.txt", "/b.txt", "songs/%2e%2e/b.txt"] {
        assert_eq!(now(files.read(bad, 9)), Err(Error::BadName), "{bad}");
        assert_eq!(now(files.write(bad, b"x")), Err(Error::BadName), "{bad}");
        assert_eq!(now(files.delete(bad)), Err(Error::BadName), "{bad}");
        assert_eq!(now(files.rename("b.txt", bad)), Err(Error::BadName), "{bad}");
        assert_eq!(now(files.rename(bad, "c")), Err(Error::BadName), "{bad}");
    }
    assert_eq!(now(files.list("..")), Err(Error::BadName));
}

#[cfg(feature = "local")]
mod device {
    use super::*;
    use crate::local::Folder;

    #[test]
    fn a_folder_on_the_device() {
        let root = tempfile::tempdir().unwrap();
        same_everywhere(&Folder::open(root.path()).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_do_not_lead_outside() {
        use std::os::unix::fs::symlink;

        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret"), b"secret").unwrap();
        let root = tempfile::tempdir().unwrap();
        symlink(outside.path(), root.path().join("out")).unwrap();
        symlink(outside.path().join("secret"), root.path().join("link")).unwrap();
        symlink("../../..", root.path().join("up")).unwrap();
        let files = Folder::open(root.path()).unwrap();

        assert_eq!(now(files.list("")).unwrap(), []);
        assert!(now(files.list("out")).is_err());
        assert!(now(files.read("out/secret", 99)).is_err());
        assert!(now(files.read("link", 99)).is_err());
        assert!(now(files.write("out/new", b"x")).is_err());
        assert!(now(files.write("up/new", b"x")).is_err());
        assert!(now(files.delete("out/secret")).is_err());
        assert!(now(files.rename("link", "copy")).is_err());
        // Writing or deleting the link itself touches the link, never what it points to.
        now(files.write("link", b"mine")).unwrap();
        assert_eq!(std::fs::read(outside.path().join("secret")).unwrap(), b"secret");
        assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 1);
    }
}

#[cfg(feature = "s3")]
mod storage {
    use std::{cell::RefCell, collections::BTreeMap, time::Duration};

    use percent_encoding::percent_decode_str;
    use url::Url;

    use super::*;
    use crate::s3::{List, Response, S3, Settings, SignedRequest, Signer, Transport};

    const SECRET: &str = "not-a-real-secret-key";

    fn settings() -> Settings<'static> {
        Settings {
            endpoint: "https://s3.example.com",
            bucket: "my-bucket",
            region: "auto",
            key_id: "example-key-id",
            secret: SECRET,
        }
    }

    /// A bucket in memory that answers signed requests the way S3 does, two keys to a page.
    #[derive(Default)]
    struct Fake {
        objects: RefCell<BTreeMap<String, Vec<u8>>>,
        copy_fails: bool,
    }

    fn answer(status: u16, body: Vec<u8>) -> Result<Response> {
        Ok(Response { status, body })
    }

    fn encode(key: &str) -> String {
        percent_encoding::utf8_percent_encode(key, percent_encoding::NON_ALPHANUMERIC).to_string()
    }

    impl Transport for Fake {
        async fn send(&self, request: &SignedRequest, body: &[u8], limit: u64) -> Result<Response> {
            let url = Url::parse(&request.url).unwrap();
            assert_eq!(url.host_str(), Some("s3.example.com"));
            assert!(!request.url.contains(SECRET));
            let path = percent_decode_str(url.path()).decode_utf8().unwrap();
            let key = path.strip_prefix("/my-bucket/").unwrap().to_owned();
            let query: BTreeMap<_, _> = url.query_pairs().into_owned().collect();
            assert!(query.contains_key("X-Amz-Signature"));
            let mut objects = self.objects.borrow_mut();
            if key.is_empty() {
                let prefix = query.get("prefix").cloned().unwrap_or_default();
                let mut found = BTreeMap::new();
                for (key, data) in objects.iter() {
                    let Some(rest) = key.strip_prefix(&prefix) else { continue };
                    match rest.split_once('/') {
                        Some((folder, _)) => found.insert(format!("{prefix}{folder}/"), None),
                        None => found.insert(key.clone(), Some(data.len())),
                    };
                }
                let from: usize = query.get("continuation-token").map_or(0, |t| t.parse().unwrap());
                let mut xml = "<ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">\
                               <Name>my-bucket</Name><EncodingType>url</EncodingType>".to_owned();
                if from + 2 < found.len() {
                    xml += &format!("<NextContinuationToken>{}</NextContinuationToken>", from + 2);
                }
                for (key, size) in found.iter().skip(from).take(2) {
                    let key = encode(key);
                    xml += &match size {
                        Some(size) => format!("<Contents><ETag>\"e\"</ETag><Key>{key}</Key>\
                            <LastModified>2026-01-02T03:04:05.000Z</LastModified><Size>{size}</Size></Contents>"),
                        None => format!("<CommonPrefixes><Prefix>{key}</Prefix></CommonPrefixes>"),
                    };
                }
                return answer(200, (xml + "</ListBucketResult>").into_bytes());
            }
            match request.method.as_str() {
                "HEAD" => answer(if objects.contains_key(&key) { 200 } else { 404 }, vec![]),
                "GET" => match objects.get(&key) {
                    Some(data) if data.len() as u64 > limit => Err(Error::TooLarge),
                    Some(data) => answer(200, data.clone()),
                    None => answer(404, vec![]),
                },
                "PUT" => {
                    let Some((_, source)) = request.headers.first() else {
                        objects.insert(key, body.to_vec());
                        return answer(200, vec![]);
                    };
                    if self.copy_fails {
                        return answer(200, b"<Error><Code>InternalError</Code></Error>".to_vec());
                    }
                    let source = percent_decode_str(source).decode_utf8().unwrap();
                    let data = objects[source.strip_prefix("/my-bucket/").unwrap()].clone();
                    objects.insert(key, data);
                    answer(200, b"<CopyObjectResult></CopyObjectResult>".to_vec())
                }
                "DELETE" => {
                    objects.remove(&key);
                    answer(204, vec![])
                }
                method => panic!("{method}"),
            }
        }
    }

    fn storage(folder: &str) -> S3<Fake> {
        S3::new(Signer::new(settings()).unwrap(), folder, Fake::default()).unwrap()
    }

    #[test]
    fn a_folder_of_a_bucket() {
        same_everywhere(&storage("apps/music"));
        same_everywhere(&storage(""));
    }

    #[test]
    fn long_listings_come_in_pages() {
        let files = storage("x");
        for n in 0..7 {
            now(files.write(&format!("{n}"), b"x")).unwrap();
        }
        assert_eq!(now(files.list("")).unwrap().len(), 7);
    }

    #[test]
    fn a_failed_copy_keeps_the_original() {
        let fake = Fake { copy_fails: true, ..Fake::default() };
        let files = S3::new(Signer::new(settings()).unwrap(), "", fake).unwrap();
        now(files.write("a", b"x")).unwrap();
        assert_eq!(now(files.rename("a", "b")), Err(Error::BadAnswer));
        assert_eq!(now(files.read("a", 9)).unwrap(), b"x");
    }

    #[test]
    fn settings_are_checked_and_never_printed() {
        for endpoint in ["http://s3.example.com", "https://a@b.example", "https://s3.example.com/path", "s3"] {
            assert!(Signer::new(Settings { endpoint, ..settings() }).is_err(), "{endpoint}");
        }
        for bucket in ["ab", "UPPER", "a..b", "-ab", "a/b"] {
            assert!(Signer::new(Settings { bucket, ..settings() }).is_err(), "{bucket}");
        }
        assert!(Signer::new(Settings { region: "A B", ..settings() }).is_err());
        assert!(Signer::new(Settings { secret: "short", ..settings() }).is_err());
        let signer = Signer::new(settings()).unwrap();
        let link = signer.get("a", Duration::from_secs(60), &[]).unwrap();
        for shown in [format!("{:?}", settings()), format!("{signer:?}"), format!("{link:?}")] {
            assert!(!shown.contains(SECRET) && !shown.contains("example"), "{shown}");
        }
    }

    #[test]
    fn links_stay_on_the_named_object() {
        let signer = Signer::new(settings()).unwrap();
        let minute = Duration::from_secs(60);
        for bad in ["../a", "a/../b", "%2e%2e", "a//b"] {
            assert!(signer.get(bad, minute, &[]).is_err(), "{bad}");
            assert!(signer.put(bad, minute).is_err(), "{bad}");
            assert!(signer.delete(bad, minute).is_err(), "{bad}");
            assert!(signer.copy(bad, "a", minute).is_err(), "{bad}");
            assert!(signer.copy("a", bad, minute).is_err(), "{bad}");
        }
        assert!(signer.put("folder/", minute).is_ok());
        assert!(signer.get("a", Duration::ZERO, &[]).is_err());
        assert!(signer.get("a", Duration::from_millis(1500), &[]).is_err());
        assert!(signer.get("a", crate::s3::MAX_LINK + minute, &[]).is_err());
        assert!(signer.get("a", minute, &[("x-amz-acl", "public-read")]).is_err());
        assert!(signer.list(List { prefix: "no-slash", ..List::default() }, minute).is_err());
        let bad_token = List { continuation: Some("a\nb"), ..List::default() };
        assert!(signer.list(bad_token, minute).is_err());
        let copy = signer.copy("a b", "c", minute).unwrap();
        assert_eq!(copy.headers, [("x-amz-copy-source".to_owned(), "/my-bucket/a%20b".to_owned())]);
        assert!(copy.url.contains("x-amz-copy-source"));
    }
}
