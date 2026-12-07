use super::{analyze_local, replica::Replica};
use anyhow::{Context, Result, bail};
use ente_core::Session;
use ente_ml::indexing::{self, AnalyzeImageRequest, ImageSource};
use ente_photos::{
    files::{self, File, Kind},
    ml_commit::{self, Indexed, IndexedFace, Upload},
    ml_data::{self, Hydrated, Wanted},
    ml_store::MlStore,
};

pub(super) async fn run(
    album: Option<i64>,
    limit: Option<usize>,
    dry_run: bool,
    store: &MlStore,
    session: &Session,
    replica: &Replica<'_>,
) -> Result<()> {
    let ids = replica.files(album, None, None, |rows| {
        let mut ids = Vec::new();
        for entry in rows {
            let entry = entry?;
            if entry.owner_id == session.user_id && entry.file?.kind == Kind::Image {
                ids.push(entry.id);
            }
        }
        Ok(ids)
    })?;
    let mut processed = 0usize;
    let mut skipped = 0usize;
    let mut paths = None;
    for id in ids {
        if limit.is_some_and(|limit| processed >= limit) {
            break;
        }
        let file = replica.files_with_ids(album, &[id].into(), |rows| {
            rows.next().context("file disappeared from replica")??.file
        })?;
        let wanted = Wanted {
            file_id: id,
            key: Some(&file.key),
            faces: true,
            clip: true,
        };
        let mut remote = ml_data::hydrate(session, store, &[wanted]).await?;
        let (_, outcome) = remote.pop().context("missing index lookup result")?;
        let (faces, clip, existing) = match outcome {
            Hydrated::Absent => (true, true, None),
            Hydrated::Found {
                stored_faces,
                stored_clip,
                json,
            } => (!stored_faces, !stored_clip, json),
            Hydrated::Unreadable(e) => {
                return Err(e).context(format!("cannot read index for {id}"));
            }
            Hydrated::Unavailable => bail!("remote index unavailable for {id}"),
        };
        if !faces && !clip {
            skipped += 1;
            continue;
        }
        if !dry_run {
            if paths.is_none() {
                paths = Some(analyze_local::initialize(false).await?);
            }
            let indexed = analyze(
                session,
                &file,
                faces,
                clip,
                paths.as_ref().context("missing model paths")?,
            )
            .await?;
            ml_commit::commit(
                session,
                store,
                &indexed,
                &Upload {
                    key: &file.key,
                    existing: existing.as_deref(),
                    client: "ente-headless-ml",
                    flags: 0,
                },
            )
            .await?;
        }
        processed += 1;
    }
    indexing::release_ml_runtime();
    println!(
        "{}",
        serde_json::json!({"dry_run":dry_run, "pending":if dry_run {processed} else {0}, "indexed":if dry_run {0} else {processed}, "skipped":skipped})
    );
    Ok(())
}

async fn analyze(
    session: &Session,
    file: &File,
    faces: bool,
    clip: bool,
    paths: &ente_ml::ModelPaths,
) -> Result<Indexed> {
    let original = files::download(
        session,
        file.id,
        &file.key,
        &file.header,
        tempfile::NamedTempFile::new,
    )
    .await?;
    let result = indexing::analyze_image(AnalyzeImageRequest {
        file_id: file.id,
        source: ImageSource::Path(
            original
                .path()
                .to_str()
                .context("invalid temporary path")?
                .to_owned(),
        ),
        run_faces: faces,
        run_clip: clip,
        run_pets: false,
        generate_face_crops: false,
        model_paths: paths.clone(),
    })?;
    Ok(Indexed {
        file_id: file.id,
        width: result.decoded_image_size.width.into(),
        height: result.decoded_image_size.height.into(),
        faces: result.faces.map(|rows| {
            rows.into_iter()
                .map(|face| IndexedFace {
                    face_id: face.face_id,
                    box_xyxy: face.detection.box_xyxy,
                    landmarks: face.detection.keypoints.to_vec(),
                    score: face.detection.score,
                    blur: face.blur_value,
                    embedding: face.embedding,
                })
                .collect()
        }),
        clip: result.clip.map(|c| c.embedding),
    })
}
