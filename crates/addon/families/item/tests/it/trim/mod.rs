//! Armour trims (`item::trim`): the vanilla table, the `TrimDataPacket` lists, the world gate
//! and the template-item filter of world start. The folder has no pack format, so there is no
//! chain, round trip of a document or stack accessor to test.

mod common;
mod corpus;
mod filter;
mod gate;
mod packet;
mod table;
