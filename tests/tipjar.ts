import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Tipjar } from "../target/types/tipjar";

describe("tipjar", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.tipjar as Program<Tipjar>;

  it("Can send a tip!", async () => {
    // Use the provider's wallet as the user
    const user = anchor.getProvider().wallet;
    
    // Create a vault account (this will be the recipient)
    const vault = anchor.web3.Keypair.generate();
    
    // Create a tip account
    const tip = anchor.web3.Keypair.generate();
    
    // Add your test here.
    const tx = await program.methods.sendTip("Alice", new anchor.BN(1000000000))
      .accounts({
        tip: tip.publicKey,
        user: user.publicKey,
        vault: vault.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([tip])
      .rpc();
    console.log("Your transaction signature", tx);
  });
});
