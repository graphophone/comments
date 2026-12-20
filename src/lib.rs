use std::sync::Arc;

use anyhow::Result;
use tonic::transport::Server;

use crate::{
    config::Config, database::CommentsDb, message_queue::NotificationsPublisher,
    proto::comments_server::CommentsServer, service::CommentsService,
};

pub mod config;
mod database;
mod message_queue;
mod proto;
mod service;

pub async fn run(conf: Config) -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(if cfg!(debug_assertions) {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .init();

    let addr = "0.0.0.0:8080".parse()?;

    let rabbitmq_conn = lapin::Connection::connect(
        &conf.rabbitmq.addr,
        lapin::ConnectionProperties::default().enable_auto_recover(),
    )
    .await?;
    let notifications_publisher = Arc::new(
        NotificationsPublisher::build(
            &rabbitmq_conn,
            conf.rabbitmq.notifications_queue.clone().into(),
        )
        .await?,
    );

    let comments_db = Arc::new(CommentsDb::build(&conf.database).await?);

    let comments_service = CommentsService::new(
        Arc::clone(&comments_db),
        Arc::clone(&notifications_publisher),
    );

    println!("starting comments service");
    Server::builder()
        .add_service(CommentsServer::new(comments_service))
        .serve(addr)
        .await?;

    println!("stopping comments service");
    Ok(())
}
