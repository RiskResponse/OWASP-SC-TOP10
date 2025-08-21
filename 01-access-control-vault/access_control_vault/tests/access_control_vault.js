import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";
import { BN } from "bn.js";

const provider = anchor.AnchorProvider.local();
anchor.setProvider(provider);
describe("vault_safe", () => {
  const payer = provider.wallet.payer;

  it("only the owner (signer) can withdraw", async () => {
    const program = anchor.workspace.VaultSafe;

const owner = Keypair.generate();

const [vaultPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("vault"), owner.publicKey.toBuffer()],
  program.programId
);

await program.methods
  .initVault()
  .accounts({
    vault: vaultPda,
    owner: owner.publicKey,
    payer: payer.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([owner, payer])
  .rpc();

await program.methods
  .deposit(new BN(100))
  .accounts({
    vault: vaultPda,
    owner: owner.publicKey,
  })
  .signers([owner])
  .rpc();

const attacker = Keypair.generate();
let failed = false;
try {
  await program.methods
    .withdraw(new BN(50))
    .accounts({
      vault: vaultPda,
      owner: attacker.publicKey,
    })
    .signers([attacker])
    .rpc();
} catch (e) {
  failed = true;
}
expect(failed).to.equal(true);

await program.methods
  .withdraw(new BN(50))
  .accounts({
    vault: vaultPda,
    owner: owner.publicKey,
  })
  .signers([owner])
  .rpc();

const vaultAcc = await program.account.vault.fetch(vaultPda);
expect(vaultAcc.balance.toNumber()).to.equal(50);
});
});
