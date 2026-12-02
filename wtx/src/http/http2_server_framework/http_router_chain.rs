use crate::{
  collections::{ArrayVectorCopy, DynVectorU8},
  http::http2_server_framework::http_router_node::HttpRouterNode,
};

/// A chain that leads to an endpoint
#[derive(Clone, Debug)]
pub struct HttpRouterChain {
  leafs: DynVectorU8<HttpRouterNode, 1>,
  steps: ArrayVectorCopy<HttpRouterNode, 4>,
}

impl HttpRouterChain {
  pub(crate) const fn new(
    leafs: DynVectorU8<HttpRouterNode, 1>,
    steps: ArrayVectorCopy<HttpRouterNode, 4>,
  ) -> Self {
    Self { leafs, steps }
  }

  pub(crate) fn leafs(&self) -> &[HttpRouterNode] {
    &self.leafs
  }

  pub(crate) const fn leafs_mut(&mut self) -> &mut DynVectorU8<HttpRouterNode, 1> {
    &mut self.leafs
  }

  pub(crate) const fn steps(&self) -> &ArrayVectorCopy<HttpRouterNode, 4> {
    &self.steps
  }
}
