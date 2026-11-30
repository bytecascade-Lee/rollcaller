use crate::credential::Store;
use std::sync::LazyLock;

const CREDENTIAL_SERVICE_KEY: &str = "com.serene.client.rollcaller";

static CREDENTIAL_SERVICE: LazyLock<Store> = crate::credential::open(CREDENTIAL_SERVICE_KEY)?;
